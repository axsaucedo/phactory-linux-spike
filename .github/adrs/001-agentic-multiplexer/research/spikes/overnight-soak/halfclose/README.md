# A lost end of file after a half-close, on macOS

The long protocol fuzz found a "truncated frame" request that got no answer for 5 s, where the battery waits 2 s. The request is `truncated-focus.bin`: a header that promises 64 bytes, then 19, then the client shuts down its writing side and waits.

The daemon should read the 19 bytes, then the end of file, and close. About once in 5,000 tries it never sees the end of file and waits out its 5 s request deadline (`REQUEST_DEADLINE` in `src/server.rs`).

It is not ph. `srv.c` is a 30-line C server that reads the same way (a blocking `read` with `SO_RCVTIMEO`), and it loses the end of file just as often. `srv_poll.c` waits with `poll` before each `read`, and it never lost one in 30,000 tries. A client that closes the socket outright, as `ph` and every real client does, never lost one either in 30,000.

To see it:

```sh
cc -O2 -o tmp/srv srv.c && cc -O2 -o tmp/srv_poll srv_poll.c
tmp/srv ~/.ph-soak-hc.sock &   # then:
python3 send.py ~/.ph-soak-hc.sock truncated-focus.bin 20000   # prints the five slowest; 5.0 s ones are the lost ends
kill %1; rm -f ~/.ph-soak-hc.sock
```

Or against ph itself: start `ph daemon ~/.ph-soak-hc.sock <state> <log>` and run the same `send.py`; 2 of 20,000 took 5.001 s on 2026-12-23.
