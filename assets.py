# Rebuild the original little aerobatic aircraft. Only the Python stdlib is used.
from pathlib import Path
from math import sin,cos,pi,sqrt
from struct import pack
ROOT=Path(__file__).resolve().parent
OUT=ROOT/'src'
points=[]
faces=[]
def sub(a,b):return tuple(i-j for i,j in zip(a,b))
def dot(a,b):return sum(i*j for i,j in zip(a,b))
def cross(a,b):return (a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0])
def avg(seq):return tuple(sum(items)/len(seq) for items in zip(*seq))
def ix(a):
    a=tuple(round(q*48) for q in a)
    assert all(-128<=q<128 for q in a),a
    if a not in points:points.append(a)
    return points.index(a)
def tr(a,b,c,col,up):
    n=cross(sub(b,a),sub(c,a))
    length=sqrt(dot(n,n))
    if length<1e-7:return
    if dot(n,up)<0:n=tuple(-q for q in n)
    faces.append((ix(a),ix(b),ix(c),col,*(round(120*q/length) for q in n)))
def poly(ps,col,up):
    for i in range(1,len(ps)-1): tr(ps[0],ps[i],ps[i+1],col,up)
def bridge(a,b,cols):
    center=avg(a+b)
    for j in range(len(a)):
        k=(j+1)%len(a)
        rim=[a[j],b[j],b[k],a[k]]
        col=cols[j%len(cols)] if type(cols) is list else cols
        poly(rim,col,sub(avg(rim),center))
def body(sections,n=10):
    prev=None
    for z,y,rx,ry,mat in sections:
        row=[(rx*sin(2*pi*j/n),y+ry*cos(2*pi*j/n),z) for j in range(n)]
        if prev:bridge(prev,row,mat)
        else:poly(row,mat,(0,0,-1))
        prev=row
    poly(prev,mat,(0,0,1))
R,I,G,M,Y,B=0,1,2,3,4,5
# Red fuselage, a continuous ivory cheatline and a painted underside.
c=[R,R,I,R,R,M,M,R,R,I,R,R]
body([(-1.77,.05,.07,.07,R),(-1.46,.04,.115,.14,c),(-.72,.01,.21,.23,c),
      (-.36,.0,.28,.29,I),(.06,0,.327,.34,c),(.51,-.006,.335,.335,c),
      (.96,-.01,.303,.29,c),(1.02,-.01,.314,.30,M),(1.23,-.01,.27,.258,R),
      (1.27,-.01,.22,.214,M)],12)
# Blue glass bubble with a bright coaming and a thin canopy frame.
body([(-.66,.19,.07,.07,M),(-.42,.26,.168,.171,G),(-.15,.31,.214,.22,G),
      (-.10,.31,.216,.22,M),(.18,.30,.188,.165,G),(.385,.219,.111,.085,G)],10)
body([(1.29,-.01,.108,.108,M),(1.38,-.01,.146,.146,Y),(1.50,-.01,.095,.095,Y),
      (1.56,-.01,.025,.025,Y)],8)
def wing(rows,s):
    prev=None
    for x,cy,cz,chord,t,color in rows:
        shape=[(-.53,0),(-.08,1),(.35,.77),(.5,0),(.36,-.7),(-.28,-.47)]
        row=[(s*x,cy+dy*t,cz+dz*chord) for dz,dy in shape]
        if prev:bridge(prev,row,color)
        else:poly(row,color,(-s,0,0))
        prev=row
    poly(prev,color,(s,0,0))
for side in (-1,1):
    wing([(.18,-.091,.295,1.00,.105,R),(.46,-.084,.293,.97,.099,R),
        (1.18,-.02,.206,.856,.083,R),(1.26,-.01,.196,.85,.08,I),
        (1.36,.0,.187,.83,.079,R),(1.67,.044,.15,.782,.07,I),
        (2.08,.112,.102,.707,.06,R),(2.23,.148,.085,.588,.055,R),
        (2.30,.185,.08,.40,.042,Y)],side)
    # Aileron seams and navigation lights.
    for x0,x1,cy,cy1,z,z1 in [(.54,1.14,-.063,-.01,-.15,-.177),(1.72,2.06,.055,.116,-.19,-.205)]:
        poly([(side*x0,cy,z),(side*x1,cy1,z1),(side*x1,cy1+.009,z1+.025),
            (side*x0,cy+.009,z+.025)],M,(0,1,0))
    wing([(.03,.07,-1.37,.55,.048,R),(.54,.098,-1.446,.46,.042,R),
        (.68,.114,-1.47,.397,.037,I),(.87,.14,-1.50,.303,.033,R),
        (.93,.156,-1.51,.19,.022,R)],side)
    # Painted wing insignia, sitting just above the camber.
    x=side*.894
    for r,mat,y in [(.229,I,.046),(.15,B,.065),(.074,I,.077)]:
        poly([(x+side*r*sin(pi*i/5),y+.094*r*sin(pi*i/5)-.046*r*cos(pi*i/5),
               .212+r*cos(pi*i/5)) for i in range(10)],mat,(0,1,0))
    # Short gold leading edges and a stepped blue fin flash. Each surface
    # is part of the depth-tested model, including in the old chase camera.
    for a,b in [((.45,-.02,.706),(1.16,.04,.578)),((1.70,.10,.482),(2.08,.151,.396))]:
        x0,y0,z0=a
        x1,y1,z1=b
        poly([(side*x0,y0,z0),(side*x1,y1,z1),(side*x1,y1+.012,z1-.034),
              (side*x0,y0+.012,z0-.028)],Y,(0,1,0))
    for n in range(3):
        xx=1.772+.083*n
        yy=.121+n*.014
        poly([(side*xx,yy,.115),(side*(xx+.037),yy+.006,.105),
              (side*(xx+.094),yy+.015,.246),(side*(xx+.046),yy+.008,.266)],I,(0,1,0))
    # Separate glass panels catch the sky, above a dark cockpit sill.
    poly([(side*.032,.52,-.068),(side*.081,.506,-.056),
          (side*.076,.477,.088),(side*.033,.484,.148)],I,(0,1,0))
    poly([(side*.073,.475,-.39),(side*.128,.507,-.186),
          (side*.109,.511,-.163),(side*.039,.461,-.39)],G,(0,1,0))
    poly([(side*.22,.331,-.162),(side*.195,.295,.184),
          (side*.19,.267,.168),(side*.218,.292,-.152)],M,(side,1,0))
    # Small exhaust slots along the upper cowling.
    for j in range(4):
        z=.55+.096*j
        r=.207-.011*j
        y=.27-.008*j
        poly([(side*r,y,z),(side*(r-.066),y+.048,z+.025),
              (side*(r-.066),y+.048,z+.073),(side*r,y,z+.055)],M,(side,1,0))
    # Air intake and manifold detail.
    for j in range(3):
        z=.625+j*.105
        poly([(side*.33,.055,z),(side*.33,-.048,z),(side*.327,-.05,z+.05),
              (side*.327,.06,z+.05)],M,(side,0,0))
# Vertical tail fin with a racing stripe.
prev=None
for y,z0,z1,r,mat in [(.075,-1.78,-.89,.053,R),(.35,-1.78,-1.236,.044,R),
  (.50,-1.76,-1.35,.04,I),(.69,-1.73,-1.48,.033,R),(.737,-1.684,-1.55,.022,Y)]:
    row=[(-r,y,z0),(-r,y,z1),(r,y,z1),(r,y,z0)]
    if prev:bridge(prev,row,mat)
    prev=row
poly(prev,Y,(0,1,0))
for side in (-1,1):
    # Tail pennant matches the painted wing roundel.
    poly([(side*.059,.198,-1.72),(side*.056,.291,-1.702),
          (side*.055,.288,-1.43),(side*.054,.194,-1.35)],B,(side,0,0))
    tr((side*.07,.212,-1.67),(side*.07,.282,-1.669),(side*.07,.256,-1.467),I,(side,0,0))
prop_start=len(points)
# Propeller is rotated at runtime.
for sign in (-1,1):
    prev=None
    for length,chord,color in [(.08,.04,M),(.53,.077,M),(.92,.053,M),(1.01,.039,Y),(1.045,.02,Y)]:
        row=[(sign*(dx*chord-length*.055),sign*length-.01,1.312+dz) for dx,dz in [(-1,-.012),(1,.012)]]
        if prev:poly([*prev,*row[::-1]],color,(0,0,1))
        prev=row
data=b''.join(pack('<3b',*p) for p in points)+b''.join(pack('<3HB3b',*f) for f in faces)
(OUT/'aero.bin').write_bytes(data)
(OUT/'aero.rs').write_text(f'''// Generated by assets.py
const VERTICES:usize={len(points)};
const FACES:usize={len(faces)};
const PROP:usize={prop_start};
const DATA:&[u8;{len(data)}]=include_bytes!("aero.bin");
''')
print('Aircraft:',len(points),'vertices,',len(faces),'triangles,',len(data),'bytes')
