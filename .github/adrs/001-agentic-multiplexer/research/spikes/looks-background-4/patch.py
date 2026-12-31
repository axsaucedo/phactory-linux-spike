"""Puts the light behind the panes into the copy of ph in tmp/bg4/ph-src (play.sh makes it): ground.glsl into the shader, two settings, and slower eases."""
import pathlib, subprocess
B=pathlib.Path(__file__).resolve().parents[6]; P=B/"tmp/bg4/ph-src"
def sub(f,*prs):
    t=subprocess.check_output(["git","-C",str(B),"show",f"eb214c9:{f}"],text=True)
    for a,b in prs:
        assert t.count(a)==1,(f,a,t.count(a)); t=t.replace(a,b)
    (P/f).write_text(t)
sub("src/look.rs",
("pub const CURSOR: usize = 10;\npub const SETTINGS: [Setting; 11]","pub const CURSOR: usize = 10;\npub const GROUND: usize = 11;\npub const LEVEL: usize = 12;\npub const SETTINGS: [Setting; 13]"),
('"ripple", "sparks"], 3, Some(\'r\')),\n','"ripple", "sparks"], 3, Some(\'r\')),\n    set("ground", "what the agents do, as light behind the panes", &["off", "swell", "aurora", "strings", "tide", "contours", "dots", "rise"], 0, Some(\'u\')),\n    set("level", "how strong that light is", &["low", "medium", "high"], 1, Some(\'i\')),\n'))
sub("src/fx.rs",
("use crate::look::{COLOURS, COPY, CURSOR, FLOW, GLOW, LOGO,","use crate::look::{COLOURS, COPY, CURSOR, FLOW, GLOW, GROUND, LEVEL, LOGO,"),
("const COUNT: u32 = 350;","const COUNT: u32 = 350;\n/// How long the light behind the panes takes to rise or to sink: a small line may be quick, half a window may not.\nconst CALM: u32 = 1200;"),
("        _ => MOVE,\n    }\n}\n\nfn between","        _ => CALM,\n    }\n}\n\nfn between"),
("(from, counts, self.start(COUNT))","(from, counts, self.start(CALM))"),
("size(self.ring.0, 0), self.ring.1.stamp(now) << 8);","size(self.ring.0, 0), self.ring.1.stamp(now) << 8 | (l.get(GROUND) as u32) << 4 | l.get(LEVEL) as u32);"))
g=(B/".github/adrs/001-agentic-multiplexer/research/spikes/looks-background-4/ground.glsl").read_text()
sub("shader/phactory.glsl",
("void mainImage(out vec4 fragColor",g+"\nvoid mainImage(out vec4 fragColor"),
("            col = mix(PAPER, col, fade);\n","            if (!lab && !ghost && !(hit == 0 && side)) col = ground(col, p, q, s, now, hit, hit == actI && FOCUSED, vec4(side ? sideEnd : ORG.x, bodyTop, ORG.x + GRID.x * CELL.x, foot), nTabs);\n            col = mix(PAPER, col, fade);\n"))
