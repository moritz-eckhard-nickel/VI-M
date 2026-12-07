r"""Writes VI-M's mouse pictures for the key caps as SVG (bin\symbole in the play folder).

python make-symbole.py   (in this folder). Each file can also be edited by hand or in a vector
editor: only the paths' d is read, filled by the even-odd rule (a shape inside another is a hole).
"""
import math, os

R_OUT, R_IN = 28, 21          # body radius, inner radius (stroke 7)
TOP_C, BOT_C = 32, 70         # centres of the top and bottom arcs

def y_on(x, cy, top=True):
    d = math.sqrt(max(R_IN ** 2 - (x - 32) ** 2, 0))
    return cy - d if top else cy + d

BODY = f"M4 {TOP_C} A{R_OUT} {R_OUT} 0 0 1 60 {TOP_C} V{BOT_C} A{R_OUT} {R_OUT} 0 0 1 4 {BOT_C} Z"

def left_window(x_end):
    return f"M11 40 V{TOP_C} A{R_IN} {R_IN} 0 0 1 {x_end} {y_on(x_end, TOP_C):.2f} V40 Z"

def right_window(x_start):
    return f"M{x_start} 40 V{y_on(x_start, TOP_C):.2f} A{R_IN} {R_IN} 0 0 1 53 {TOP_C} V40 Z"

PALM = f"M11 47 H53 V{BOT_C} A{R_IN} {R_IN} 0 0 1 11 {BOT_C} Z"

def wheel_big():
    # a slot cut round the wheel, the wheel filled inside it
    return ["M28 14 H36 V36 H28 Z", "M30 17 Q32 15.5 34 17 V33 Q32 34.5 30 33 Z"]

def arrow(tip_y, base_y, half=8):
    return f"M32 {tip_y} L{32 + half} {base_y} H{32 - half} Z"

def side(forward_pressed):
    # forward above, back below, on the left flank; the one to press solid
    fw = "M-6 46 H0 V60 H-6 Z" if forward_pressed else "M-2 47 H0 V59 H-2 Z"
    bk = "M-2 63 H0 V75 H-2 Z" if forward_pressed else "M-6 62 H0 V76 H-6 Z"
    return [fw, bk]

def mouse(left=True, right=True, big_wheel=False):
    gap = (25, 39) if big_wheel else (28.5, 35.5)
    paths = [BODY]
    if left:
        paths.append(left_window(gap[0]))
    if right:
        paths.append(right_window(gap[1]))
    paths.append(PALM)
    if big_wheel:
        paths += wheel_big()
    return paths

PICTURES = {
    "mouse-left": mouse(left=False),
    "mouse-right": mouse(right=False),
    "mouse-middle": mouse(big_wheel=True),
    "wheel-up": mouse(big_wheel=True) + [arrow(53, 66)],
    "wheel-down": mouse(big_wheel=True) + [arrow(84, 71)],
    "wheel": mouse(big_wheel=True) + [arrow(51, 61, 7), arrow(86, 76, 7)],
    "mouse-move": mouse(),
    "mouse-back": mouse() + side(False),
    "mouse-forward": mouse() + side(True),
    # the space bar: a line down, across and up again
    "space": ["M4 60 H10 V74 H54 V60 H60 V80 H4 Z"],
}

here = os.path.dirname(os.path.abspath(__file__))
for name, paths in PICTURES.items():
    # One path: the even-odd rule cuts the windows in any SVG viewer as in the game.
    body = '  <path fill-rule="evenodd" d="' + "\n           ".join(paths) + '"/>'
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-8 0 72 100" fill="currentColor" fill-rule="evenodd">\n'
           f'  <!-- VI-M: {name} (make-symbole.py) -->\n{body}\n</svg>\n')
    with open(os.path.join(here, name + ".svg"), "w", encoding="utf-8", newline="\n") as f:
        f.write(svg)
print("written:", ", ".join(PICTURES))
