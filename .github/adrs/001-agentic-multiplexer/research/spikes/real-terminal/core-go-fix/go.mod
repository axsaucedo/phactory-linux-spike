module amuxgo

go 1.26.0

require go.mitchellh.com/libghostty v0.0.0

// build.sh clones go-libghostty at a pinned commit into the worktree's tmp/;
// fetching the vanity import path through the Go proxy hung in this spike.
replace go.mitchellh.com/libghostty => ../../../../../../../tmp/clones/go-libghostty
