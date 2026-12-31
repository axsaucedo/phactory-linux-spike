package main

import "testing"

func TestQfilter(t *testing.T) {
	in := "a\x1b[cb\x1b[>c\x1b[6n\x1b[?2026$p\x1b[?u\x1b[>1u\x1b[<u\x1b[>q\x1b[2 q\x1b[14t\x1b[22;0t\x1b[>4;2m\x1b[>4n" +
		"\x1b]10;?\x1b\\\x1b]10;#ffffff\x07\x1b]4;1;?\x07\x1b]7501;?\x07\x1b]0;title\x07\x1bP+q544e\x1b\\\x1bP$qm\x1b\\\x1b_Ga=q,i=1;AAAA\x1b\\\x1b_Ga=T,f=24;AAAA\x1b\\\x1b[31mred\x1b[0m"
	want := "ab\x1b[>1u\x1b[<u\x1b[2 q\x1b[22;0t\x1b[>4;2m\x1b[>4n\x1b]10;#ffffff\x07\x1b]0;title\x07\x1bP+q544e\x1b\\\x1b_Ga=T,f=24;AAAA\x1b\\\x1b[31mred\x1b[0m"
	for split := 1; split < len(in); split++ { // every split point across two reads
		var f qfilter
		got := string(f.run([]byte(in[:split]))) + string(f.run([]byte(in[split:])))
		if got != want {
			t.Fatalf("split %d:\n got %q\nwant %q", split, got, want)
		}
	}
}
