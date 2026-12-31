// A stand-in agent for the showpieces: prints a believable screen, then reports the state it is sent
// as a line ("working", "blocked", "done", "error", "idle", with OSC 7501) like a real one. In C so
// the pane's label shows its own name. "flood N" prints N lines.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <termios.h>
#include <unistd.h>
#define FG "\x1b[38;2;200;200;200m"
#define DIM "\x1b[38;2;120;120;126m"
#define BLU "\x1b[38;2;150;150;255m"
#define GRN "\x1b[38;2;110;200;120m"
#define RED "\x1b[38;2;230;110;110m"
#define ORG "\x1b[38;5;215m"
#define NL "\r\n"
int main(int c, char **v) {
    const char *n = strrchr(v[0], '/'); n = n ? n + 1 : v[0];
    struct termios t; if (!tcgetattr(0, &t)) { t.c_lflag &= ~ECHO; tcsetattr(0, TCSANOW, &t); }
    printf("\x1b[2J\x1b[H");
    if (!strcmp(n, "builder")) printf(BLU "● " FG "Read src/layout.rs" NL DIM "  ⎿  191 lines" NL BLU "● " FG "Update src/layout.rs" NL GRN "  + pub fn split(&mut self, at: PaneId) {" NL RED "  - pub fn split(&mut self, at: u32) {" NL BLU "● " FG "The split now keeps the pane's size." NL NL ORG "❯ " FG);
    else if (!strcmp(n, "reviewer")) printf(ORG "review" FG "  api-refactor" NL NL FG "Running " GRN "make test" NL DIM "  c01 split and close      ok   0.4s" NL "  c02 copy mode            ok   1.1s" NL "  c03 wheel and drag       ok   0.6s" NL NL FG "› ");
    else printf(GRN "~/work/api " FG "$ git log --oneline | head -4" NL ORG "a1f09c2 " FG "feat: rounded corners" NL ORG "77be410 " FG "fix: keep the size on a split" NL ORG "0d3f5aa " FG "test: a slow client" NL ORG "c8de944 " FG "docs: how frames are sent" NL GRN "~/work/api " FG "$ ");
    fflush(stdout);
    char l[512];
    while (fgets(l, sizeof l, stdin)) {
        l[strcspn(l, "\n")] = 0;
        if (!strncmp(l, "flood ", 6)) { for (int i = 0, m = atoi(l + 6); i < m; i++) printf("line %d the quick brown fox" NL, i); fflush(stdout); continue; }
        char *m = strchr(l, ' '); if (m) *m++ = 0;
        printf("\x1b]7501;state=%s%s%s%s\x1b\\", l, strcmp(l, "blocked") ? "" : ":kind=permission", m && *m ? ":msg=" : "", m && *m ? m : ""); // msg is base64
        fflush(stdout);
    }
    pause(); return 0;
}
