"""puts one line under the title of every page: what it can do in the official release; and writes the list release.md. Edit MARK and run it again."""
import os; HERE=os.path.dirname(os.path.abspath(__file__)); V='v0.11.0'; TAG='> **In the official release '+V+':**'
OK,WAY,LATER='works as written','works with a change','needs a later version'
MARK=[
('The course',[
 ('course/README.md','FieldCraft in two days',OK,'both days, every exercise clicked through in its window'),
 ('course/joints.md','A short session on joints',OK,'both models made and solved with it'),
 ('course/silent.md',"What the program won't tell you",OK,'all five models made and solved with it'),
 ('course/overview.md','One page to show',OK,'nothing to run'),
 ('course/trainer.md','For the trainer',OK,'says what differs in later versions'),
]),
('Reports',[
 ('report/README.md','A report for the client: how to fill it in',OK,'written for it'),
 ('report/template.md','The empty template',OK,'nothing to run'),
 ('report/bracket.md','Filled in: lifting bracket',OK,'made with it'),
]),
('The trust guide',[
 ('trust/README.md','The checklist',OK,'the mass is read as a weight, because *Mass Properties* came later'),
 ('trust/rules.md','The eight rules',OK,'every number but the fatigue lives of rule 5, which need a later version'),
 ('trust/which-joint.md','Which joint should I use?',WAY,'glued, touching and a spring that only pulls on one side work. The rod that only pulls by itself needs PR 2065'),
 ('trust/joints.md','Does a joint pass on what it should?',OK,'the measurements of ties and couplings give the same numbers'),
 ('trust/loads.md','Does the load arrive as typed?',OK,'the same numbers. One exception: a pressure on a shell that was picked by its face is refused; pick the element faces'),
 ('trust/mesh/README.md','How fine must the mesh be?',WAY,'not run again on the release, but nothing in it is newer. The warning at its end is a trial of ours'),
 ('trust/benchmarks.md','The published benchmarks',OK,'LE4 to R0031/3 and the heat tests were run on it, with the same numbers. Its own list: 630 of 640 values met'),
 ('trust/coverage.md','What is proven',WAY,'as the table says, except: **no buckling of shells, no fatigue, no material data that change with temperature**'),
 ('trust/readouts.md','Is the number on the screen right?',WAY,'written for develop; not read again on the release'),
 ('trust/changes.md','Does the result still belong to the model?',WAY,'written for develop. **In the release a set typed as node or element numbers is not marked when the mesh is made again**'),
 ('trust/silent.md','The silent errors',WAY,'the cases with a script were run again and are the same. Those about fatigue, and case 43, can\'t happen there. **Two more can,** both named on the page'),
 ('trust/ready.md','What stands behind "ready today"',WAY,'holds, except: thin-walled parts can\'t be checked for buckling in shells'),
]),
('Examples',[
 ('runway/README.md','Crane runway beam',OK,'clicked through; the mass is read as a weight'),
 ('bracket/README.md','Bolted bracket',OK,'clicked through'),
 ('portal/README.md','Portal frame',OK,'clicked through'),
 ('heated-plate/README.md','Heated plate',OK,'clicked through, with the steps in bricks. The temperature as a formula needs a later version'),
 ('plate/README.md','Stiffened plate (buckling)',OK,'the steps in the app, in bricks, clicked through. The comparison in shells needs a later version'),
 ('panel/README.md','Panel to full yield',OK,'clicked through'),
 ('lug/README.md','Pin in a hole',OK,'clicked through; all 24 cases give the same numbers'),
 ('vessel/README.md','Vessel with nozzle',OK,'same numbers'),
 ('tower/README.md','Twenty-storey building',OK,'same numbers'),
 ('elbow/README.md','Pipe elbows',OK,'one size run again, same numbers'),
 ('steel/README.md','Eurocode sheet for beams and tubes',OK,'same numbers; it stands beside the program'),
 ('meshing/README.md','From imported CAD to a good mesh',WAY,'steps and sizes as written, except *Growth rate* in a local size and quadratic shells, which came later. Its numbers are from develop'),
]),
('Whole jobs',[
 ('job-bracket/README.md','Welded lifting bracket',OK,'same numbers. The program\'s own fatigue life, which the report does not use, needs a later version'),
 ('job-shaft/README.md','Stepped shaft with a keyway',OK,'it makes a slightly different mesh: movement and frequencies the same, the shoulders within 3 % of the page, the end of the keyway up to 9 % higher. The fatigue is added up by hand there anyway'),
 ('job-post/README.md','Post on a base plate',OK,'same numbers'),
 ('job-platform/README.md','Steel platform',WAY,'the quick model with beams gives the same numbers. **Buckling in shells is refused**'),
 ('job-channel/README.md','Sheet-metal channel',WAY,'with triangles (`tri3`) as written. With quads at 4 mm the mesh fails at the holes, which PR 1563 cures'),
 ('job-frame/README.md','Frame under a motor and pump',OK,'same numbers'),
 ('job-lug/README.md','Lifting lug on a shackle pin',OK,'same numbers, with the tricks for the pushed pin. Friction with yielding needs PR 2140 and 2153'),
 ('job-hub/README.md','Hub shrunk on a motor shaft',WAY,'the press fit as written. The torque until it slips needs PR 2140 and 2153'),
 ('job-shock/README.md','Shelf under a shock',OK,'same numbers'),
 ('job-fan/README.md','Fan on a console',OK,'same numbers'),
 ('job-clip/README.md','Plastic snap-fit hook',WAY,'the force and the strain of the bent hook as written. The push until it snaps needs PR 2140'),
 ('job-cylinder/README.md','Hydraulic cylinder',WAY,'stress, yielding, bursting and what stays after an overload as written. **The life after an overload (step 3) needs a later version:** *Probe* gives the final state there for every increment'),
 ('job-pipe/README.md','Hot pipe with an elbow',OK,'same numbers'),
 ('job-saddle/README.md','Pressure vessel on two saddles',OK,'same numbers, but for step 2b, the loose saddle, which needs our branch'),
 ('job-tank/README.md','Open steel tank',LATER,'the stress is as written, but **the buckling of its wall, which decides, is refused in shells**'),
 ('job-hot-arm/README.md','Steel arm between hot tank and cold wall',OK,'same numbers'),
 ('job-truck/README.md','Equipment bracket on a truck',OK,'same numbers'),
 ('job-flange/README.md','Bolted pipe flange with a gasket',WAY,'the slice model as written. The sector needs *Growth rate* in a local size, which came later'),
 ('job-bolt/README.md','Hanger on two preloaded bolts',LATER,'as on develop: without friction only. The job needs PR 2140, 2153, 2169 and 2183'),
 ('job-foot/README.md','Column foot that opens on one side',WAY,'with the help shown in `today.py`, same numbers. The job as written needs PR 2065'),
 ('job-cover/README.md','Sheet-metal machine cover',OK,'made with it, the way through the app clicked through'),
 ('job-motor/README.md','Motor bracket milled from aluminium',OK,'made with it, by commands; not clicked through in the app'),
 ('job-cleanup/README.md','Bracket from a messy supplier file',LATER,'needs our trials *Fit Bodies* and *Remove Details*'),
]),
]
SIGN={OK:'✔',WAY:'◐',LATER:'✘'}
if __name__=='__main__':
    out=['# What works in the official release\n','**The official release is [FieldCraft v0.11.0](https://github.com/tangency-labs/fieldcraft/releases/tag/v0.11.0) of 16 December 2026,** the one the download page calls *Latest*. Nearly everything here was run again with it on 2 January 2027; the lines say where not. AI-assisted.\n','**For daily use: [what I can sign, check twice, or should not do](today.md), one page.**\n\n**In one sentence:** the course runs completely, and nearly every example gives the same numbers as the newest version; what is missing is buckling of shells, fatigue, and temperatures that are typed as a formula or change the material.\n','✔ works as written · ◐ works with a change, or only in part · ✘ needs a later version\n']
    n=[0,0,0]
    for head,rows in MARK:
        out.append('## %s\n\n| | Page | In v0.11.0 |\n|---|---|---|'%head)
        for f,t,k,why in rows:
            n[[OK,WAY,LATER].index(k)]+=1; out.append('| %s | [%s](%s) | %s |'%(SIGN[k],t,f,why))
            if f.endswith('template.md'): continue
            p=os.path.join(HERE,f); s=open(p).read().split('\n'); up='../'*f.count('/')
            line='%s %s %s. %s. [All pages](%srelease.md)'%(TAG,SIGN[k],k,why[0].upper()+why[1:],up)
            i=next(i for i,l in enumerate(s) if l.startswith('# ')); s=[l for j,l in enumerate(s) if not l.startswith(TAG)]
            while i+1<len(s) and s[i+1]=='': s.pop(i+1)
            s[i+1:i+1]=['',line,'']; open(p,'w').write('\n'.join(s))
        out.append('')
    out.append(open(os.path.join(HERE,'release-tail.md')).read()); open(os.path.join(HERE,'release.md'),'w').write('\n'.join(out)); print(n)
