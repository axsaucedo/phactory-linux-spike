"""What a click could do, frame by frame, in the numbers the shader would use."""
import numpy as np
import icons as I
CH, REACH, TAU = I.CH, 1.0, 2 * np.pi
def hash_(n): n = n * .1031 % 1; n = n * (n + 33.33); return n * (n + n) % 1                     # as in the shader
def aa(d, w): u = np.clip((d - w + .55) / 1.1, 0, 1); return 1 - u * u * (3 - 2 * u)
def shine(base, c, a): return np.clip(base + c * np.clip(a, 0, 1)[..., None] * (1 - base * .6), 0, 1)
def ink(base, c, a): return base + (c - base) * np.clip(a, 0, 1)[..., None]
def stroke(b, c, line, light): return shine(ink(b, c, line), c, light * (1 - np.clip(line, 0, 1)))
LASTS = dict(sparks=450, press=300, ring=400)
def frame(im, how, ms, X, Y, name, kind, turn, down=False, S=23):
    """im: the window without this icon. X, Y: the corner of its cap."""
    im = im.copy(); u = ms / LASTS[how]; h, w = im.shape[:2]; on = 0 <= u < 1
    y, x = np.mgrid[:h, :w] + .5
    sd = I.rounded(x, y, X, Y, X + S, Y + S, S * .38); d = np.maximum(sd, 0)
    k = (1 - u) ** 2; c = I.field(X + S / 2, Y + S / 2, turn); free = (sd > 0) * (1 - np.minimum(im.max(axis=2) / .6, 1))
    dy = 0
    if on and how == 'press': dy = 2 if ms < 110 else 1 if ms < 180 else 0
    if on and how in ('sparks', 'press'):
        im = shine(im, c, (np.exp(-d / 3) * .55 + np.exp(-d * d / (CH * CH * .55)) * .34) * k * free * (1.25 if how == 'press' else 1))
    if on and how == 'sparks':                                                                   # cursorLight, from the middle of the cap
        for i in range(9):
            n = i + 63.0; a = (1.571 if down else -1.571) + (hash_(n) - .5) * 2.2; fast = CH * (1.6 + 2.6 * hash_(n + .37))
            qx, qy = X + S / 2 + np.cos(a) * fast * u, Y + S / 2 + np.sin(a) * fast * u * (.55 if down else 1) + CH * 2.6 * u * u * (.4 if down else 1)
            r = np.hypot(x - qx, y - qy)
            im = stroke(im, I.mix(I.cycle(turn + hash_(n + .71)), I.WHITE, .45 * (1 - u)), aa(r, 2.3 * (1 - u * .6)) * (1 - u * u) * free, np.exp(-r / 4) * .6 * k * free)
    I.onto(im, I.icon(kind, name, S, True, 9, (X, Y), turn), X - 9, Y - 9 + dy)
    if on and how == 'ring':
        a = (np.arctan2(y - Y - S / 2, x - X - S / 2) / TAU + .25) % 1; head = 1.25 * (1 - (1 - u) ** 2); back = head - a
        back = np.where(back < 0, 9, back); out = 1 - np.clip((u - .7) / .3, 0, 1)
        t = np.exp(-back * 5) * out * np.clip(back / .04, 0, 1); e = np.abs(sd - 1)
        im = stroke(im, I.mix(c, I.WHITE, (.9 * np.exp(-back * 9))[..., None]), aa(e, 1.3) * np.minimum(t * 1.6, 1), t * np.exp(-e / 2.5) * .5)
    return im
