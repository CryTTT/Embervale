"""Bake FBX Binary exports from Mixamo Default Character. Requires ufbx==0.0.5."""
import json
import math
from pathlib import Path
import sys

import ufbx

CLIPS = ["Breathing Idle", "Walking", "Running", "Standing Jump", "Sword And Shield Slash"]
CHAINS = [("Hips", "Neck")]
for side in ("Left", "Right"):
    for chain in (("Arm", "ForeArm", "Hand"), ("UpLeg", "Leg", "Foot")):
        CHAINS.extend((side+a, side+b) for a, b in zip(chain, chain[1:]))


def positions(scene):
    nodes = list(scene.nodes)
    return {n.name.split(":")[-1]: n.node_to_world.c3 for n in nodes}


def direction(a, b):
    length = math.dist(a, b)
    # Default Character faces +Z with right on -X. Ignore root travel and scale.
    return [round(sign*(end-start)/length, 5) for sign, start, end in zip((-1, 1, -1), a, b)]


def bake(path):
    scene = ufbx.load_file(str(path))
    anim = scene.anim
    seconds = anim.time_end - anim.time_begin
    if not 0 < seconds <= 60:
        raise ValueError(f"Invalid clip duration in {path}")
    count = round(seconds*30)
    frames = []
    for i in range(count+1):
        pose = positions(scene.evaluate(anim, anim.time_begin + seconds*i/count))
        frames.append([direction(pose[a], pose[b]) for a, b in CHAINS])
    print(path.name, count, flush=True)
    return frames


if __name__ == "__main__":
    clips = [bake(Path(sys.argv[1]) / (name+".fbx")) for name in CLIPS]
    # Align the two gaits at right toe-off, remove the duplicated loop endpoint.
    for index, offset in [(1, 10), (2, 5)]:
        cycle = clips[index][:-1]
        clips[index] = cycle[offset:] + cycle[:offset]
    clips[0].pop()
    clips[3] = clips[3][20:37]  # Only airborne frames
    clips[4] = clips[4][5:15]   # First cross cut, no second swing
    Path(__file__).with_name("motion.json").write_text(json.dumps(clips, allow_nan=False, separators=(",", ":")))
