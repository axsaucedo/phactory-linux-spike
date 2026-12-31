# send one request file N times to a daemon; print the slowest answers
import socket, sys, time
sock, path, n = sys.argv[1], sys.argv[2], int(sys.argv[3])
b = open(path, 'rb').read()
worst = []
for i in range(n):
    s = socket.socket(socket.AF_UNIX); s.settimeout(10)
    t = time.time()
    s.connect(sock); s.sendall(b)
    try: s.shutdown(socket.SHUT_WR)
    except OSError: pass
    try:
        r = s.recv(100)
    except socket.timeout:
        r = b'TIMEOUT'
    dt = time.time() - t
    s.close()
    worst.append((dt, i, r[:1]))
worst.sort(reverse=True)
print([(round(d, 3), i, r) for d, i, r in worst[:5]])
