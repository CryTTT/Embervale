"""Blender 4.5 background exporter for the Embervale character renderer."""
from pathlib import Path
import sys
import json
import bpy
import numpy as np
from mathutils import Matrix

source = Path(sys.argv[-1])
out = Path(__file__).resolve().parent / 'rigs'
if '--output' in sys.argv:
    out = Path(sys.argv[sys.argv.index('--output')+1]).resolve()
out.mkdir(exist_ok=True)
# Blender Z-up -> game Y-up. Mixamo's right hand is on the negative X side.
basis = Matrix.Diagonal((-1., 1., -1., 1.))
world = Matrix((( -1,0,0,0),(0,0,1,0),(0,1,0,0),(0,0,0,1)))

def load(name):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 30
    bpy.ops.import_scene.fbx(filepath=str(source / (name+'.fbx')), use_anim=True, use_image_search=False)
    return next(o for o in bpy.context.scene.objects if o.type == 'ARMATURE')

def short(name):
    return name.split(':')[-1]

def vec(v):
    return [round(x,6) for x in v]

def save(name,data):
    (out/name).write_text(json.dumps(data,separators=(',',':'),allow_nan=False))

def bake_detail(images, filename):
    # Preserve the source's tangent-space normals as data, without a display
    # transform. The alpha channel carries specular strength where supplied.
    def find(*tokens):
        for img in images[1:]:
            name = Path(img.filepath).stem.lower()
            if any(token in name for token in tokens):
                return img
        return None
    normal = find('normal','stdnm','_nrm','_nor','_nm')
    if normal is None:
        return
    spec = find('specular','_spec','gloss')
    side = 1024
    def read(img):
        img.colorspace_settings.name = 'Non-Color'
        if img.size[:] != (side,side):
            img.scale(side,side)
        pixels = np.empty(side*side*4, dtype=np.float32)
        img.pixels.foreach_get(pixels)
        return pixels.reshape((-1,4))
    packed = read(normal)
    packed[:,3] = read(spec)[:,:3].mean(axis=1) if spec else 0.36
    data = bpy.data.images.new('Embervale detail', width=side, height=side, alpha=True, is_data=True)
    data.alpha_mode = 'CHANNEL_PACKED'
    data.pixels.foreach_set(packed.ravel())
    data.file_format = 'PNG'
    data.save(filepath=str(out/('detail_'+filename)))
    print('detail',filename,'specular',spec is not None,flush=True)
    bpy.data.images.remove(data)

def bake_actor(i):
    rig = load('Sword And Shield Slash (%d)'%i)
    bones = list(rig.data.bones)
    idx = {b.name:j for j,b in enumerate(bones)}
    transform = world @ rig.matrix_world
    joints = [(short(b.name),idx[b.parent.name] if b.parent else -1,vec(transform @ b.head_local)) for b in bones]
    parts = []
    for obj in bpy.context.scene.objects:
        if obj.type!='MESH':
            continue
        mesh = obj.data
        mesh.calc_loop_triangles()
        mat = world @ obj.matrix_world
        normal = mat.to_3x3().inverted().transposed()
        groups = {g.index:idx[g.name] for g in obj.vertex_groups if g.name in idx}
        vertices = []
        for v in mesh.vertices:
            w = sorted([(g.weight,groups[g.group]) for g in v.groups if g.group in groups and g.weight>0],reverse=True)[:4]
            if not w:
                w = [(1.,idx[rig.data.bones[0].name])]
            total = sum(a for a,b in w)
            w += [(0.,0)]*(4-len(w))
            vertices.append((vec(mat@v.co),vec((normal@v.normal).normalized()),[b for a,b in w],vec(a/total for a,b in w)))
        for slot,material in enumerate(mesh.materials):
            images = [n.image for n in material.node_tree.nodes if n.type=='TEX_IMAGE' and n.image and n.image.size[0]]
            if not images:
                continue
            img = images[0]
            print('surface',i,obj.name,material.name,len(vertices),img.filepath.split('\\')[-1],flush=True)
            filename = 'skin%d_%d.png'%(i,len(parts))
            bake_detail(images,filename)
            if max(img.size)>1024:
                img.scale(1024,1024)
            img.file_format = 'PNG'
            img.save(filepath=str(out/filename))
            uv = mesh.uv_layers.active.data
            faces = []
            for tri in mesh.loop_triangles:
                if tri.material_index == slot:
                    for j in tri.loops:
                        u,v = uv[j].uv
                        faces.append([mesh.loops[j].vertex_index,round(u,6),round(1-v,6)])
            parts.append([filename,vertices,faces])
    assert parts
    save('actor%d.json'%i,[joints,parts])

def bake_clip(name,first,last,offset=0):
    rig=load(name)
    bones=list(rig.pose.bones)
    rest=[b.bone.matrix_local.inverted() for b in bones]
    frames=[]
    if last is None:
        last = int(rig.animation_data.action.frame_range[1])-1
    for i in range(first,last):
        bpy.context.scene.frame_set(i+1)
        rotations={}
        local=[]
        for b,inv in zip(bones,rest):
            rotation=(basis @ b.matrix @ inv @ basis).to_quaternion().normalized()
            rotations[b.name]=rotation
            q=rotations[b.parent.name].inverted() @ rotation if b.parent else rotation
            local.append(vec((q.x,q.y,q.z,q.w)))
        frames.append(local)
    print('clip',name,rig.animation_data.action.frame_range[:],len(frames),flush=True)
    return [[short(b.name) for b in bones],frames[offset:]+frames[:offset]]

for i in range(1,5):
    bake_actor(i)
clips=[bake_clip('Breathing Idle',0,298), bake_clip('Walking',0,31,10),
       bake_clip('Running',0,21,5), bake_clip('Standing Jump',19,39),
       bake_clip('Sword And Shield Slash',2,16)]
for name in ('Sword And Shield Idle','Left Strafe','Right Strafe','Running Backward','Standing Aim Overdraw'):
    clips.append(bake_clip(name,0,None))
save('clips.json',clips)
