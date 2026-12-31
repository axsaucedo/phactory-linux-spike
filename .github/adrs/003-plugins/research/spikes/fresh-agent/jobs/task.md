Write a plugin for ph called `jobs`, in `$PH_DIR/plugins/jobs/`. The file `plugin-page.md` in this folder is the documentation; there is no other.

Background jobs are described in the file `jobs.json` in this folder, which another program rewrites at any time: a list of `{"id", "name", "state", "question", "log"}`, where state is running, asking, finished or failed.

- While `ph jobs feed PATH/jobs.json` runs, each job is a row in ph's sidebar, changed within two seconds of the file. A job that asks counts as waiting for the person, with its question. A job that leaves the file leaves the sidebar. A file that is half written or missing for a moment changes nothing and does not end the feed.
- Opening a row shows the end of the job's log and follows it.
- `ph jobs PATH/jobs.json` prints the jobs, one per line.
- The sidebar entry of the plugin says how many are running.

A ph is running for you to try it in. When you are done, say in a few lines what you built, how you checked it, and everything in the documentation that was missing, wrong or made you guess.

You have 38 tool calls, so put several steps in one. Write files with the shell: the file tools reach only this folder.
