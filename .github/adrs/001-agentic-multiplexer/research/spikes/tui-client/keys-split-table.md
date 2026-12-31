| pane | key | direct | amux | tmux |
|---|---|---|---|---|
| kitty | a | `a` | same | same |
| kitty | é (text) | `é` | same | same |
| kitty | enter | `^M` | same | same |
| kitty | shift-enter | `^[[13;2u` | same | (nothing) |
| kitty | ctrl-enter | `^[[13;5u` | same | (nothing) |
| kitty | alt-enter | `^[[13;3u` | same | `^[^M` |
| kitty | tab | `^I` | same | same |
| kitty | shift-tab | `^[[9;2u` | same | `^[[Z` |
| kitty | backspace | `^?` | same | same |
| kitty | alt-backspace | `^[[127;3u` | same | `^[^?` |
| kitty | esc | `^[[27u` | same | `^[` |
| kitty | ctrl-c | `^[[99;5u` | same | `^C` |
| kitty | ctrl-r | `^[[114;5u` | same | `^R` |
| kitty | ctrl-l | `^[[108;5u` | (nothing) | (nothing) |
| kitty | ctrl-a | `^[[97;5u` | (nothing) | (nothing) |
| kitty | ctrl-shift-a | `^[[97;6u` | (nothing) | (nothing) |
| kitty | ctrl-/ | `^[[47;5u` | same | `^_` |
| kitty | alt-b | `^[[98;3u` | same | `^[b` |
| kitty | alt-. | `^[[46;3u` | same | `^[.` |
| kitty | alt-1 | `^[[49;3u` | (nothing) | (nothing) |
| kitty | up | `^[[A` | same | same |
| kitty | shift-up | `^[[1;2A` | same | same |
| kitty | ctrl-left | `^[[1;5D` | same | same |
| kitty | alt-left | `^[[1;3D` | same | same |
| kitty | home | `^[[H` | same | `^[[1~` |
| kitty | end | `^[[F` | same | `^[[4~` |
| kitty | pgup | `^[[5~` | same | same |
| kitty | delete | `^[[3~` | same | same |
| kitty | f1 | `^[[P` | same | `^[OP` |
| kitty | f5 | `^[[15~` | same | same |
| kitty | shift-f5 | `^[[15;2~` | same | same |
| kitty | f12 | `^[[24~` | same | same |
| legacy | a | `a` | same | same |
| legacy | é (text) | `é` | same | same |
| legacy | enter | `^M` | same | same |
| legacy | shift-enter | `^[[27;2;13~` | same | (nothing) |
| legacy | ctrl-enter | `^[[27;5;13~` | same | (nothing) |
| legacy | alt-enter | `^[^M` | same | same |
| legacy | tab | `^I` | same | same |
| legacy | shift-tab | `^[[Z` | same | same |
| legacy | backspace | `^?` | same | same |
| legacy | alt-backspace | `^[^?` | same | same |
| legacy | esc | `^[` | same | same |
| legacy | ctrl-c | `^C` | same | same |
| legacy | ctrl-r | `^R` | same | same |
| legacy | ctrl-l | `^L` | (nothing) | (nothing) |
| legacy | ctrl-a | `^A` | (nothing) | (nothing) |
| legacy | ctrl-shift-a | `^A` | (nothing) | (nothing) |
| legacy | ctrl-/ | `^_` | same | same |
| legacy | alt-b | `^[b` | same | same |
| legacy | alt-. | `^[.` | same | same |
| legacy | alt-1 | `^[1` | (nothing) | (nothing) |
| legacy | up | `^[[A` | same | same |
| legacy | shift-up | `^[[1;2A` | same | same |
| legacy | ctrl-left | `^[[1;5D` | same | same |
| legacy | alt-left | `^[[1;3D` | same | same |
| legacy | home | `^[[H` | same | `^[[1~` |
| legacy | end | `^[[F` | same | `^[[4~` |
| legacy | pgup | `^[[5~` | same | same |
| legacy | delete | `^[[3~` | same | same |
| legacy | f1 | `^[OP` | same | same |
| legacy | f5 | `^[[15~` | same | same |
| legacy | shift-f5 | `^[[15;2~` | same | same |
| legacy | f12 | `^[[24~` | same | same |
| events | paste 2 lines | `^[[200~line1^Jline2^[[201~` | same | same |
| events | paste 3 lines | - | `^[[200~one^Jtwo^Jthree^[[201~` | `^[[200~one^Jtwo^Jthree^[[201~` |
| events | click | `^[[<0;6;7M^[[<0;6;7m` | `^[[<0;6;11M^[[<0;6;11m` | `^[[<0;6;11M^[[<0;6;11m` |
| events | wheel up | `^[[<64;6;7M` | `^[[<64;6;11M` | `^[[<64;6;11M` |
| events | focus out+in | `^[[O^[[I` | same | same |
| events | wheel over the other pane | `^[[<64;6;7M` | `^[[<64;6;11M` | `^[[<64;6;11M` |
| events | click the other pane | `^[[<0;6;7M^[[<0;6;7m` | `^[[I^[[<0;6;11M^[[<0;6;11m` (other pane: `^[[O`) | `^[[I^[[<0;6;11M^[[<0;6;11m` (other pane: `^[[O`) |
| events | then type a | - | `a` | `a` |

expected click rows: {'amux': {'right': 11, 'left': 11}, 'tmux': {'right': 11, 'left': 11}}
seconds: {'amux': 31.0, 'tmux': 32.8}
