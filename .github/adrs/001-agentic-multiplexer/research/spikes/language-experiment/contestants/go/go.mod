module phverify

go 1.26.0

require go.mitchellh.com/libghostty v0.0.0

// build.sh copies or clones go-libghostty at a pinned commit into the worktree's tmp/.
replace go.mitchellh.com/libghostty => ../../../../../../../../tmp/clones/go-libghostty
