# restamp.py <in> <out> <version> [abi type] [platform]: rewrites the metadata of an extension by hand.
import sys
data = bytearray(open(sys.argv[1], "rb").read())
foot = len(data) - 512  # eight fields of 32 bytes, written in the order 8 to 1, then 256 bytes for the signature
def field(number, text):
    at = foot + (8 - number) * 32
    data[at:at + 32] = text.encode().ljust(32, b"\0")
field(3, sys.argv[3])
if len(sys.argv) > 4: field(5, sys.argv[4])
if len(sys.argv) > 5: field(2, sys.argv[5])
open(sys.argv[2], "wb").write(data)
