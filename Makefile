# make takes a path with a blank in it for two, and rm would then get the folder above. So neither this folder, nor the one make runs in, nor the home folder may have one.
$(if $(filter 1,$(words $(abspath $(MAKEFILE_LIST)))),,$(error This folder has a blank in its path, which make cannot handle. Please move it to a path without one))
$(if $(filter 2,$(words $(CURDIR)/ $(HOME)/)),,$(error The folder that make runs in or your home folder has a blank in its path, which make cannot handle))

# phactory. Run `make help` for the targets.

# The one place the Ghostty library is pinned. The checksum is the one in the
# release's own SHA256SUMS, copied here so a changed file on the server fails.
GHOSTTY_VT_VERSION := 1.1.0
GHOSTTY_VT_SHA256  := b5f38b438b152a9814ecb17b97b8303e61a56533613034f4486af4395def236a
GHOSTTY_VT_URL     := https://release.files.ghostty.org/libghostty-vt/$(GHOSTTY_VT_VERSION)/ghostty-vt-$(GHOSTTY_VT_VERSION).xcframework.zip
GHOSTTY_DIR        := deps/ghostty-vt

# The one place the editor is pinned that shows pages: a project of its own, and the two engines that
# it is built from. EDITOR_FROM=PATH takes a commit from a checkout, before it is pushed.
EDITOR_AT    := 8a5af521725ecef77b16d8c9a4e31c6805d889de
EDITOR_FROM  ?= https://github.com/axsaucedo/md-editor.git
VIM_AT       := 65793cb2e2f39382825e16088dacf1fd620ca114
VIM_FROM     ?= https://github.com/axsaucedo/rustvim.git
MERMAID_AT   := 179e9606c6318dbfde90f9ae6b22a882464389bb
MERMAID_FROM ?= https://github.com/axsaucedo/micro-mermaid.git
# The Phactory Floor, a plugin that comes with ph. It is built with the editor above. Where its repository cannot be read, ph is built without it.
FLOOR_AT     := 05807786e7240e1e767bae26f1fa07b968f56db1
FLOOR_FROM   ?= https://github.com/axsaucedo/phactory-floor.git
FLOOR_BUILT  := shipped/floor/bin shipped/floor/target shipped/floor/store.py shipped/floor/work.py shipped/floor/docs

PH := target/release/ph
RUNNER := target/tools/release/runner
# The test tools are a crate of their own that shares nothing with ph.
TOOLS := --manifest-path tools/runner/Cargo.toml
# And so is the app that shows notifications, the only thing here with other people's
# macOS bindings in it.
HELPER := --manifest-path helper/Cargo.toml --target-dir target/helper
APP := target/helper/φactory.app
EDITOR := deps/md-editor/target/release/md-editor
EDITOR_MAKE = $(MAKE) --no-print-directory -C deps/md-editor VIM=$(CURDIR)/deps/rustvim VIM_AT=$(VIM_AT) MERMAID=$(CURDIR)/deps/micro-mermaid MERMAID_AT=$(MERMAID_AT)
# The engine that places the parts of a Mermaid diagram. The editor is built from its repository.
MERMAID := --manifest-path micro-mermaid/Cargo.toml --target-dir target/mermaid
BASELINE := tools/runner/bench-baseline.json
DRIVE_BASELINE := tools/runner/drive-baseline.json
QUICK_LIMITS := tools/runner/quick-limits.json
DAEMON_CMD = $(CURDIR)/$(PH) daemon {sock} {state} {log} {restore}
SKILL := skills/ph/SKILL.md

# Each runner puts its sockets in a folder of its own, ~/.ph-run-<pid>, which it
# removes when it ends, also on a signal (macOS caps socket paths at 104 bytes,
# so they cannot live in the worktree), and everything else under tmp/runner.
export PH_RUNNER_TMP := $(CURDIR)/tmp/runner
# The runner starts the real client and the ph commands from this binary.
export PH_BIN = $(CURDIR)/$(PH)
# The tests run the helper without its app, where it can only write to a file.
export PH_NOTIFY_HELPER := $(CURDIR)/target/helper/release/phactory-notify
export PH_EDITOR_BIN := $(CURDIR)/$(EDITOR)
export PH_SHIPPED := $(CURDIR)/shipped

.DEFAULT_GOAL := help
.PHONY: fast fast-map fast-run fast-build record help setup build build-quick editor-source editor-fetch editor floor installable install uninstall upgrade dev-reinstall helper dist tools test test-all test-quick lint shader-check battery crash bench bench-update bench-quick bench-drive bench-drive-update bench-drive-table built answers answers-broken clean list-check ffi modgraph skill skill-check kill-check names-check skill-eval agents-real film tests

# The usual name works too. `install` is not an alias: here it puts the built ph
# on your PATH.
tests: test

help: ## Show the targets
	@grep -hE '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  make %-14s %s\n", $$1, $$2}'

setup: ## Fetch the pinned libghostty-vt into deps/ (checksum verified) and the Rust crates
	@if [ "$$(cat $(GHOSTTY_DIR)/VERSION 2>/dev/null)" = "$(GHOSTTY_VT_VERSION)" ]; then \
		echo "libghostty-vt $(GHOSTTY_VT_VERSION) is already in $(GHOSTTY_DIR)"; \
	else \
		set -e; rm -rf deps/dl $(GHOSTTY_DIR); mkdir -p deps/dl $(GHOSTTY_DIR)/lib; \
		echo "downloading libghostty-vt $(GHOSTTY_VT_VERSION)"; \
		curl -fsSL -o deps/dl/vt.zip $(GHOSTTY_VT_URL); \
		echo "$(GHOSTTY_VT_SHA256)  deps/dl/vt.zip" | shasum -a 256 -c -; \
		unzip -q deps/dl/vt.zip -d deps/dl; \
		cp deps/dl/ghostty-vt.xcframework/macos-arm64_x86_64/libghostty-vt.a $(GHOSTTY_DIR)/lib/; \
		cp -R deps/dl/ghostty-vt.xcframework/macos-arm64_x86_64/Headers $(GHOSTTY_DIR)/include; \
		echo $(GHOSTTY_VT_VERSION) > $(GHOSTTY_DIR)/VERSION; rm -rf deps/dl; \
	fi
	cargo fetch --locked
	cargo fetch --locked $(TOOLS)
	cargo fetch --locked --manifest-path helper/Cargo.toml
	@$(MAKE) --no-print-directory editor-source

# A fresh clone has no libghostty-vt yet, and build.rs cannot link without
# it, so anything that compiles fetches it first (once).
$(GHOSTTY_DIR)/VERSION:
	$(MAKE) setup

# Only one commit of each, and nothing at all when that is there. An engine that has moved is compiled
# anew with all else ($(4)), since what git unpacks has the date of its commit and cargo goes by dates.
pinned = [ "$$(git -C deps/$(1) rev-parse HEAD 2>/dev/null)" = $(3) ] || { echo "fetching $(1) $(3)"; \
	rm -rf deps/$(1) $(4) && git init -q deps/$(1) && git -C deps/$(1) fetch -q --depth 1 $(2) $(3) && git -C deps/$(1) checkout -q FETCH_HEAD; }
EDITOR_FILES := deps/md-editor/tmp deps/md-editor/target
# One at a time: with -j a fresh clone asks for it twice at once, for the editor and in `make setup`.
editor-source:
	@mkdir -p deps && lockf -k deps/editor.lock $(MAKE) --no-print-directory editor-fetch

editor-fetch:
	@$(call pinned,md-editor,$(EDITOR_FROM),$(EDITOR_AT))
	@$(call pinned,rustvim,$(VIM_FROM),$(VIM_AT),$(EDITOR_FILES))
	@$(call pinned,micro-mermaid,$(MERMAID_FROM),$(MERMAID_AT),$(EDITOR_FILES))
	@[ -e deps/md-editor/tmp/fetched ] || { $(EDITOR_MAKE) $(CURDIR)/deps/md-editor/tmp/engine/Cargo.toml $(CURDIR)/deps/md-editor/tmp/micro-mermaid/Cargo.toml \
		&& cargo fetch --locked --manifest-path deps/md-editor/Cargo.toml && touch deps/md-editor/tmp/fetched; }

editor: editor-source ## Build md-editor, which shows the pages of ph view and ph edit (deps/md-editor, at the commit pinned above)
	@$(EDITOR_MAKE) build

# No question for a login, and no error without one. What an older pin built goes only once the new one is there. bin/board finds the rest where its own
# repository has it, so that is how it lies in shipped/floor. Of its docs only the guide for cards, which the phantom reads: a Floor may have none.
floor: editor-source ## Build the Phactory Floor into shipped/floor, for ph set panel=floor, if its repository can be read (FLOOR_FROM=PATH takes a checkout)
	@if (export GIT_TERMINAL_PROMPT=0 GIT_ASKPASS=true; $(call pinned,phactory-floor,$(FLOOR_FROM),$(FLOOR_AT))) 2>/dev/null; then \
		set -e; mkdir -p deps/phactory-floor/deps; ln -sfn ../../md-editor deps/phactory-floor/deps/md-editor; \
		cargo build --release --locked --manifest-path deps/phactory-floor/Cargo.toml --target-dir deps/phactory-floor/target; \
		rm -rf $(FLOOR_BUILT); mkdir -p shipped/floor/target/release; cd deps/phactory-floor; cp -R bin store.py work.py ../../shipped/floor/; cp target/release/board ../../shipped/floor/target/release/; \
		[ ! -f docs/cards.md ] || { mkdir ../../shipped/floor/docs; cp docs/cards.md ../../shipped/floor/docs/; }; \
	else echo "The Phactory Floor cannot be fetched from $(FLOOR_FROM): one that was built or installed before stays, and without one ph works all the same."; fi

build: | $(GHOSTTY_DIR)/VERSION ## Build the ph binary (target/release/ph)
	cargo build --release --locked

# Before anything is built, which takes minutes.
installable:
	@case ":$$PATH:" in *":$(HOME)/.local/bin:"*) ;; *) echo "~/.local/bin is not on your PATH; copy $(PH) somewhere that is"; exit 1;; esac
	@test -d $(HOME)/.local/bin || { echo "~/.local/bin does not exist; copy $(PH) somewhere on your PATH"; exit 1; }

# The plugins that come with ph, into the folder $(1). A Floor that is there stays where this checkout has none, as a fresh clone without a network.
put_shipped = rm -rf $(1)/shipped.old; [ ! -d $(1)/shipped ] || mv $(1)/shipped $(1)/shipped.old; cp -R shipped $(1)/; \
	[ -x shipped/floor/bin/board ] || [ ! -x $(1)/shipped.old/floor/bin/board ] || { rm -rf $(1)/shipped/floor && mv $(1)/shipped.old/floor $(1)/shipped/; }; rm -rf $(1)/shipped.old

# The app for notifications goes with it, so that `ph setup` needs no repository.
install: installable build helper editor floor ## Copy ph to ~/.local/bin (it must exist and be on your PATH), and its app for notifications, md-editor and the Phactory Floor to ~/.local/share/ph
	@# A new file moved into place, never written over the old one: macOS kills a program whose file was
	@# changed under a running copy (the daemon), and then every ph command dies at once ("killed").
	cp $(PH) $(HOME)/.local/bin/ph.new && mv $(HOME)/.local/bin/ph.new $(HOME)/.local/bin/ph
	@mkdir -p $(HOME)/.local/share/ph && rm -rf $(HOME)/.local/share/ph/φactory.app
	@ditto $(APP) $(HOME)/.local/share/ph/φactory.app
	@cp $(EDITOR) $(HOME)/.local/share/ph/md-editor.new && mv $(HOME)/.local/share/ph/md-editor.new $(HOME)/.local/share/ph/md-editor
	@$(call put_shipped,$(HOME)/.local/share/ph)
	@echo "installed $(HOME)/.local/bin/ph. A daemon from an older build keeps running until ph restart."

# What ph setup did is taken out by ph setup --undo, which needs ph: so that comes first.
uninstall: ## Take out what make install put in ~/.local; run ph setup --undo and ph kill-server before it
	rm -f $(HOME)/.local/bin/ph $(HOME)/.local/share/ph/md-editor
	rm -rf $(HOME)/.local/share/ph/φactory.app $(HOME)/.local/share/ph/shipped
	@rmdir $(HOME)/.local/share/ph 2>/dev/null || true
	@echo "$(HOME)/.ph is yours: ph setup --undo said what is in it"

# One command for a new build. What ph setup did is done again first, by the new ph, so
# the shader, the prompt and the app are of the same build when the windows come back;
# if that fails nothing has been stopped. The restart is last, since this may run in a
# pane that goes with it: a session says what it goes on with afterwards, make upgrade
# THEN="run the bench". PH_DIR is said, or in a pane of the staging copy ph would mean that,
# and what is exported above for the tests is taken back, or setup would take the test's helper
# for the app.
CLEAN := env -u PH_SOCK -u PH_BIN -u PH_NOTIFY_HELPER -u PH_EDITOR_BIN -u PH_SHIPPED -u PH_RUNNER_TMP
REAL := $(CLEAN) PH_DIR=$(HOME)/.ph $(HOME)/.local/bin/ph
upgrade: install ## Install, do again what ph setup did, and restart ph: your window stays, tabs and agents come back. THEN="TEXT": the session that runs it is told that afterwards
	@if [ -f $(HOME)/.ph/setup.conf ]; then $(REAL) setup --again; else echo "ph setup was never told what to do; run it when you like"; fi \
		|| { echo "The new ph is installed and the running one goes on. Put right what is said above, then: ph restart"; exit 1; }
	@$(REAL) restart $${THEN:+--then "$$THEN"}

# The staging copy sets itself up, and only in its own folder: ph-dev knows no other.
dev-reinstall: build editor floor ## Put this build beside ph as ph-dev, with its shader, prompt and editor, and restart the staging copy, whose window stays; ph --dev opens one
	cp $(PH) $(HOME)/.local/bin/ph-dev.new && mv $(HOME)/.local/bin/ph-dev.new $(HOME)/.local/bin/ph-dev
	$(CLEAN) $(HOME)/.local/bin/ph-dev setup --shader --prompt
	@cp $(EDITOR) $(HOME)/.ph-dev/md-editor.new && mv $(HOME)/.ph-dev/md-editor.new $(HOME)/.ph-dev/md-editor
	@$(call put_shipped,$(HOME)/.ph-dev)
	@[ ! -d $(HOME)/.ph/logos ] || cp -R $(HOME)/.ph/logos $(HOME)/.ph-dev/
	@$(CLEAN) $(HOME)/.local/bin/ph-dev restart
	@echo "run: ph --dev   (its folder is ~/.ph-dev; the real ph is not touched)"

helper: ## Build φactory.app, which shows the notifications (target/helper), signed ad hoc; make install and ph setup do it for you
	cargo build --release --locked $(HELPER)
	@helper/bundle.sh target/helper/release/phactory-notify target/helper
	@echo "ph setup --notify signs and installs it"

# The folders in it are those that ph looks in, so that bin and share can be copied to ~/.local.
# A Rust binary holds the paths of the sources it was built from: the home folder is taken out of them.
# An archive holds the name of who made it: that is root here.
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
DIST := ph-$(VERSION)-aarch64-apple-darwin
dist: ## Make the archive of a release in tmp/dist: ph, φactory.app, md-editor and the Phactory Floor, with a checksum
	@$(MAKE) --no-print-directory list-check
	RUSTFLAGS="$${RUSTFLAGS:---remap-path-prefix=$(HOME)=~}" $(MAKE) build helper editor floor
	rm -rf tmp/dist/$(DIST)
	mkdir -p tmp/dist/$(DIST)/bin tmp/dist/$(DIST)/share/ph
	cp $(PH) tmp/dist/$(DIST)/bin/
	cp $(EDITOR) tmp/dist/$(DIST)/share/ph/
	cp -R shipped tmp/dist/$(DIST)/share/ph/
	ditto $(APP) tmp/dist/$(DIST)/share/ph/φactory.app
	cp LICENSE NOTICE tmp/dist/$(DIST)/
	COPYFILE_DISABLE=1 tar --uid 0 --gid 0 --uname root --gname wheel -C tmp/dist -czf tmp/dist/$(DIST).tar.gz $(DIST)
	cd tmp/dist && shasum -a 256 $(DIST).tar.gz > $(DIST).tar.gz.sha256

tools: editor ## Build the test runner and the fake programs (target/tools)
	cargo build --release --locked $(TOOLS) --target-dir target/tools
	cargo build --release --locked $(HELPER)

# How many workflows run at once: see "The suite runs several workflows at once" in
# adrs/verification.md for how it was chosen. JOBS=1 runs them one after the other.
JOBS := 10
comma := ,
empty :=
space := $(empty) $(empty)
# What a workflow runs with. One that passed with these very files and has not changed itself is
# not run again by `make test`: tmp/passed.txt has their checksums.
INPUTS = $(PH) $(RUNNER) target/tools/release/phfake $(PH_NOTIFY_HELPER) $(EDITOR) shipped/editor/show shipped/editor/plugin.conf shipped/floor/plugin.conf Makefile $(shell command -v tmux) $(shell command -v fzf)
WORKFLOWS = $(RUNNER) run --daemon-cmd '$(DAEMON_CMD)' --workflows tests/workflows --jobs $(JOBS) --passed tmp/passed.txt --inputs '$(subst $(space),$(comma),$(strip $(INPUTS)))'

# The binding's tests and those of the diagram engine, only when a file of theirs changed.
# $(call once,NAME,FILES,COMMAND)
once = k=$$({ sysctl -n kern.osversion; find $(2) -type f | sort | xargs shasum -a 256; } | shasum); \
	if [ -z "$(ALL)" ] && [ "$$(cat tmp/passed-$(1) 2>/dev/null)" = "$$k" ]; then echo "$(1): passed before, unchanged"; \
	else rm -f tmp/passed-$(1); $(3) && echo "$$k" > tmp/passed-$(1); fi

test: build tools ## Run every workflow in tests/workflows against ph, but for those that passed with this very ph and are unchanged (and the binding's tests)
	@mkdir -p tmp
	@$(call once,mermaid,micro-mermaid/src micro-mermaid/tests micro-mermaid/Cargo.toml Makefile $(wildcard rust-toolchain.toml),cargo test --release --locked --quiet $(MERMAID))
	@($(call once,units,src build.rs Cargo.toml Cargo.lock Makefile $(wildcard rust-toolchain.toml),cargo test --locked --quiet)) > tmp/units.log 2>&1 & units=$$!; \
	shader=; if [ -n "$(ALL)" ] && [ -x tmp/venv/bin/python ]; then tmp/venv/bin/python tools/shadercheck.py > tmp/shader.log 2>&1 & shader=$$!; fi; \
	$(WORKFLOWS) --json tmp/test.json $(if $(ALL),--all yes); bad=$$?; \
	wait $$units || bad=1; cat tmp/units.log; \
	if [ -n "$$shader" ]; then if wait $$shader; then echo "shader-check: $$(grep -c '^ok' tmp/shader.log) checks passed"; else bad=1; echo "shader-check failed:"; grep -v '^ok' tmp/shader.log; fi; \
	elif [ -n "$(ALL)" ]; then echo "shader-check: NOT RUN, its packages are not here: make shader-check"; fi; exit $$bad

test-all: ## Run everything whatever passed before: the check before a merge
	@$(MAKE) test ALL=1

# While one works: a ph without optimisation, which is there in seconds. The one that is shipped is played by test-all.
build-quick: | $(GHOSTTY_DIR)/VERSION
	cargo build --locked

test-quick: PH := target/debug/ph
test-quick: build-quick tools ## Run only the workflows whose names start with ONLY, for use while developing: make test-quick ONLY=q (or ONLY=q,p0)
	@test -n "$(ONLY)" || { echo "say which: make test-quick ONLY=q"; exit 2; }
	@mkdir -p tmp
	$(WORKFLOWS) --all yes --only '$(subst $(comma),*$(comma),$(ONLY))*' --json tmp/test-quick.json

# ph and the test tools as one program that forks itself where macOS would look at each start: see tools/fast/src/main.rs.
# Its place is laid out as this folder is, since scripts in the workflows look for the repository from the path of ph.
FAST_IN := target/fast
FAST := $(CURDIR)/$(FAST_IN)/root/
FAST_AS := target/release/ph target/tools/release/runner target/tools/release/phfake
fast-build: | $(GHOSTTY_DIR)/VERSION
	cargo build --offline --locked --manifest-path tools/fast/Cargo.toml --target-dir $(FAST_IN)
	@mkdir -p tmp $(FAST)forks $(FAST)target/release $(FAST)target/tools/release
	@for f in $$(git ls-files | cut -d/ -f1 | sort -u) deps; do [ -L $(FAST)$$f ] || ln -s $(CURDIR)/$$f $(FAST)$$f; done
	@# Only after a new build: macOS looks longer at a program that has just got one more name.
	@for n in $(FAST_AS); do [ $(FAST_IN)/debug/fast -ef $(FAST)$$n ] || ln -f $(FAST_IN)/debug/fast $(FAST)$$n; done

# Most of them wait for something real, and a fork takes little of the processor.
FAST_JOBS := 16
fast: fast-build ## While you work: the workflows that your change touches, in seconds (or make fast ONLY=q,p0). Before a merge it is make test-all
	@only='$(subst $(comma),*$(comma),$(ONLY:%=%*))'; later=; \
	[ -n "$$only" ] || { python3 -B tools/fast/choose.py > tmp/chosen || exit 1; { read -r only; read -r later; } < tmp/chosen; }; \
	[ -z "$$only" ] || FAST_SAYS=1 $(MAKE) -s fast-run RUN="$$only" || exit 1; \
	[ -z "$$later" ] || { echo "green so far, and these take longer: $$later"; $(MAKE) -s fast-run RUN="$$later"; }

fast-run:
	@# Whatever name a workflow gives a program, it has to be known which of the three it is.
	@# Another run may be under way here, so each has a list of its own and leaves the files of those that run.
	@find $(FAST)forks -type f -mtime +1 -delete
	@wrong=$(FAST)wrong-$$$$; FAST_WRONG=$$wrong FAST_LINKS=$(FAST) PH_BIN=$(FAST)target/release/ph $(FAST)target/tools/release/runner run --daemon-cmd '$(FAST)target/release/ph daemon {sock} {state} {log} {restore}' --workflows tests/workflows --jobs $(FAST_JOBS) --all yes --only '$(RUN)' --json tmp/fast.json; bad=$$?; [ ! -s $$wrong ] || { echo 'FAIL, started under a name that is none of ours:'; cat $$wrong; rm -f $$wrong; exit 1; }; exit $$bad

# A ph that counts how often each of its lines ran. macOS wants the counters at the start of a page, or all stay 0 without a word.
TRACE_FLAGS := -Cinstrument-coverage --cfg counts $(foreach s,cnts bits data,-Clink-arg=-Wl$(comma)-sectalign$(comma)__DATA$(comma)__llvm_prf_$(s)$(comma)0x4000)
# Optimized, unlike that of make fast: all workflows with a slow ph take twice as long, and some are red by that.
fast-map: ## Which workflow runs which line of ph, for make fast to choose by: all of them with a ph that counts, in the background
	@rm -rf tmp/trace/raw; mkdir -p tmp/trace/raw; python3 -B tools/fast/choose.py begin
	@CARGO_PROFILE_DEV_OPT_LEVEL=1 LLVM_PROFILE_FILE=/dev/null RUSTFLAGS='$(TRACE_FLAGS)' $(MAKE) -s fast-build FAST_IN=target/trace
	@FAST_TRACE=$(CURDIR)/tmp/trace/raw $(MAKE) -s fast-run FAST_IN=target/trace RUN='$(or $(ONLY),*)'; bad=$$?; \
	python3 -B tools/fast/choose.py learn $(CURDIR)/target/trace/debug/fast && rm -rf tmp/trace/raw && exit $$bad

record: fast-build ## What the real agents draw and get at their questions, written down for the workflows that play it (AGENTS="codex copilot claude")
	PH=$(FAST)target/release/ph python3 tools/agents-real/record.py $(AGENTS)

lint: build ## Clippy with warnings as errors, the module graph, the skill, no kills by name and no name of yours in what ph ships, the check before every commit
	cargo clippy --all-targets --locked -- -D warnings
	cargo clippy --all-targets --locked $(TOOLS) --target-dir target/tools -- -D warnings
	cargo clippy --all-targets --locked $(HELPER) -- -D warnings
	cargo clippy --all-targets --locked $(MERMAID) -- -D warnings
	python3 tools/modgraph.py check
	@$(MAKE) -s skill-check
	@$(MAKE) -s kill-check
	@$(MAKE) -s names-check

# It needs OpenGL and Python packages, which it puts in tmp/venv. Where those are, `make test-all` runs it
# too, beside the workflows: a change of the sidebar had broken it, and nobody saw that.
shader-check: build tools ## Run the Ghostty shader off screen: it compiles, and never hides a pane
	@test -x tmp/venv/bin/python || python3 -m venv tmp/venv
	@tmp/venv/bin/python -c "import moderngl, numpy, PIL, pyte" 2>/dev/null || tmp/venv/bin/python -m pip install --quiet moderngl numpy pillow pyte
	tmp/venv/bin/python tools/shadercheck.py

modgraph: ## Write the module graph in adrs/README.md again from src/ (say why it changed in the commit)
	python3 tools/modgraph.py

skill: ## Write skills/ph/SKILL.md again from src/skill.md
	cp src/skill.md $(SKILL)

# It calls a model and costs tokens, so it is no part of make test: a person runs it, after a change of
# the skill or of what a command says. KIND=tmux or KIND=lines, TASKS="tests three": see the script.
skill-eval: build tools ## Have a Sonnet do small tasks in a ph of its own with only ph skill to go by (needs claude, logged in)
	python3 tools/skill-eval/eval.py run $(or $(KIND),ph) $(TASKS)

# The real programs with a scripted model, in a ph of its own: no login and no cost. After a change of what ph knows of their questions,
# and after a new version of one of them. AGENTS="codex copilot" runs only those.
agents-real: build tools ## Try the cards for the questions of the real Codex, Copilot and Claude Code, as far as they are installed
	PH=target/release/ph python3 tools/agents-real/run.py $(AGENTS)

# A target of its own, so that a workflow can run it on a file that is out of date.
skill-check:
	@cmp -s src/skill.md $(SKILL) || { echo "$(SKILL) is not src/skill.md: run make skill"; exit 1; }

# On 26 December 2026 a test ended every agent on the Mac: it stopped its daemon by a pattern, and the
# pattern lost its quotes. The brackets keep this line from finding itself. The design
# record tells of such lines and may.
KILLS_IN := .
kill-check:
	@! git -C $(KILLS_IN) grep -n -I -E '[p]kill|[k]illall|[p]grep' -- . ':!kb' ':!.github/adrs' | grep -v -E "$$(sed 's/ *#.*//; /^$$/d' tools/kills-allowed.txt)" \
		|| { echo "These lines find processes by name or pattern, and what fits is ended on the whole Mac, the owner's agents too. Stop a process by the pid that was written down when it started (\$$!, a pid file, daemon.log). Text that is not run goes into tools/kills-allowed.txt"; exit 1; }

NAMES_IN := .
names-check:
	@tools/names-check.sh $(NAMES_IN)

battery: build tools ## The robustness battery: seven parts side by side, in seconds (SEED=N runs one again)
	@mkdir -p tmp
	$(RUNNER) battery --seed $(or $(SEED),0) --daemon-cmd '$(DAEMON_CMD)' --json tmp/battery.json

crash: build tools ## ph killed 100 times at random moments, with 22 fake agents each, in ten ph side by side (SEED=N runs one again)
	@mkdir -p tmp
	$(RUNNER) battery --only crash --seed $(or $(SEED),$$$$) --daemon-cmd '$(DAEMON_CMD)' --json tmp/crash.json

# Both are run whatever the first one says, but for 2: then nothing can be timed here.
bench: build tools ## Speed, before we publish: against tmux, and then bench-drive; not through ph heavy, whose low priority spoils it (about a minute and a half)
	@mkdir -p tmp
	$(RUNNER) bench --daemon-cmd '$(DAEMON_CMD)' --baseline $(BASELINE) --json tmp/bench.json; bad=$$?; \
	[ $$bad = 2 ] || $(RUNNER) drive --daemon-cmd '$(DAEMON_CMD)' --baseline $(DRIVE_BASELINE) --json tmp/bench-drive.json || bad=1; exit $$bad

bench-update: build tools ## Rewrite the speed baseline; the commit must say why
	@mkdir -p tmp
	$(RUNNER) bench-update --daemon-cmd '$(DAEMON_CMD)' --baseline $(BASELINE) --json tmp/bench.json

bench-quick: build tools ## Speed in seconds, after each change: the work that ph does for a key, a tab or a flood, against fixed limits; a busy Mac does not matter
	@mkdir -p tmp
	$(RUNNER) quick --daemon-cmd '$(DAEMON_CMD)' --baseline $(QUICK_LIMITS) --json tmp/bench-quick.json

# The second half of `bench`, alone.
bench-drive: build tools ## Speed of driving ph from a program: open, arrange, tell, read and wait for 15 panes, and bring them all back (about half a minute)
	@mkdir -p tmp
	$(RUNNER) drive --daemon-cmd '$(DAEMON_CMD)' --baseline $(DRIVE_BASELINE) --json tmp/bench-drive.json

bench-drive-update: build tools ## Rewrite the baseline of bench-drive; the commit must say why
	@mkdir -p tmp
	$(RUNNER) drive-update --daemon-cmd '$(DAEMON_CMD)' --baseline $(DRIVE_BASELINE) --json tmp/bench-drive.json

bench-drive-table: build tools ## The same jobs in three ways with 5, 15 and 30 panes (or PANES=15), to see where the time goes; judges nothing (6 minutes)
	@mkdir -p tmp
	$(RUNNER) drive-table --daemon-cmd '$(DAEMON_CMD)' --panes $(or $(PANES),5$(comma)15$(comma)30) --json tmp/bench-drive-table.json

# They are timed at normal priority and a build is not, so these two do not build: they say so.
built:
	@[ -x $(PH) ] && [ -x $(RUNNER) ] && [ -z "$$(find src -newer $(PH) -type f; find tools/runner/src -newer $(RUNNER) -type f)" ] || { echo "ph or the test tools are older than their sources, so this would time another ph. Build first: ph heavy make build tools"; exit 1; }

# Not in `bench`: it takes too long. ONLY=side,palette or a few words of a row; ROUNDS=10 for numbers to compare.
answers: built ## Whether each key, click and page shows something within 100 ms, with 30 panes; not through ph heavy (ROUNDS=3, about 20 minutes; ONLY=side,palette)
	@mkdir -p tmp
	$(RUNNER) answers --daemon-cmd '$(DAEMON_CMD)' --repeat $(or $(ROUNDS),3) --only '$(ONLY)' --json tmp/answers.json

answers-broken: built ## What is seen when ph is held, a file cannot be written, or a session or program is gone: to read, it judges nothing (4 minutes)
	@mkdir -p tmp
	$(RUNNER) answers-broken --daemon-cmd '$(DAEMON_CMD)' --only '$(ONLY)' --json tmp/answers-broken.json

list-check: ## Fetch every plugin of plugin-list/ as a stranger would, and compare its files with its entry; it needs the network, and make dist begins with it
	@tools/list-check.sh

ffi: ## Regenerate src/vt/ffi.rs from the library's headers (needs bindgen-cli; read the diff)
	tools/gen-ffi.sh

# Everything in it is made up, and it runs in tmp/film: the running ph is not touched.
film: build tools ## Draw docs/film.svg, the film of the README, from a real ph with stand-in agents (tools/film.py)
	python3 tools/film.py

# A run's socket folder goes only once its runner is gone (kill -0 fails), and
# only a name that ends in digits, so nothing else in the home can match.
clean: ## Remove build output and test leftovers (keeps deps/), and the socket folders of runs that died
	cargo clean
	rm -rf tmp/runner $(FLOOR_BUILT)
	@for pid in $$(ls -a $(HOME) | sed -n 's/^\.ph-run-\([0-9][0-9]*\)$$/\1/p'); do \
		kill -0 $$pid 2>/dev/null || { rm -r -f "$(HOME)/.ph-run-$$pid"; echo "removed ~/.ph-run-$$pid, of a run that died"; }; \
	done
