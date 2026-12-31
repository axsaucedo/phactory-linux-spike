# sign.py <extension> <private key> <out>: signs the way DuckDB checks it, SHA-256 over the SHA-256 of each 1 MB piece, RSA 2048.
import hashlib, subprocess, sys
data = open(sys.argv[1], "rb").read()[:-256]
parts = b"".join(hashlib.sha256(data[i:i + 2**20]).digest() for i in range(0, len(data), 2**20))
digest = hashlib.sha256(parts).digest()
sig = subprocess.run(["openssl", "pkeyutl", "-sign", "-inkey", sys.argv[2], "-pkeyopt", "digest:sha256"], input=digest, stdout=subprocess.PIPE, check=True).stdout
open(sys.argv[3], "wb").write(data + sig)
