"""A small line chart as SVG: chart(file, title, x label, y label, x range, y range, lines) with lines = (name, colour, points, 'line' | 'dash' | 'dots')."""
def chart(f,title,xl,yl,xr,yr,lines,xt,yt,w=760,h=430,left=False):
    L,R,T,B=64,20,46,56; X=lambda x:L+(x-xr[0])/(xr[1]-xr[0])*(w-L-R); Y=lambda y:h-B-(y-yr[0])/(yr[1]-yr[0])*(h-T-B)
    o=['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 %d %d" font-family="Helvetica,Arial,sans-serif" font-size="13"><rect width="100%%" height="100%%" fill="#fff"/><text x="%d" y="26" font-size="15" font-weight="600" fill="#1c2733">%s</text>'%(w,h,L,title)]
    for y in yt: o.append('<path d="M%.1f %.1fH%.1f" stroke="#e3e7eb"/><text x="%d" y="%.1f" text-anchor="end" fill="#5a6673">%g</text>'%(L,Y(y),w-R,L-8,Y(y)+4,y))
    for x in xt: o.append('<text x="%.1f" y="%d" text-anchor="middle" fill="#5a6673">%g</text>'%(X(x),h-B+20,x))
    o.append('<path d="M%d %.1fH%d" stroke="#8a95a1"/><text x="%.1f" y="%d" text-anchor="middle" fill="#1c2733">%s</text><text transform="translate(18 %.1f) rotate(-90)" text-anchor="middle" fill="#1c2733">%s</text>'%(L,Y(yr[0]),w-R,(L+w-R)/2,h-14,xl,(T+h-B)/2,yl))
    ly=T+10; lx=L+16 if left else w-R-250
    for name,col,pts,kind in lines:
        q=[(X(x),Y(y)) for x,y in pts if xr[0]<=x<=xr[1] and yr[0]<=y<=yr[1]*1.0001]
        if kind=='dots': o+=['<circle cx="%.1f" cy="%.1f" r="4.5" fill="%s" stroke="#fff"/>'%(a,b,col) for a,b in q]; o.append('<circle cx="%d" cy="%d" r="4.5" fill="%s"/>'%(lx+12,ly,col))
        else: d=' stroke-dasharray="6 5"' if kind=='dash' else ''; o.append('<polyline fill="none" stroke="%s" stroke-width="2.2"%s points="%s"/><path d="M%d %dh24" stroke="%s" stroke-width="2.2"%s/>'%(col,d,' '.join('%.1f,%.1f'%p for p in q),lx,ly,col,d))
        o.append('<text x="%d" y="%d" fill="#1c2733">%s</text>'%(lx+32,ly+4,name)); ly+=20
    open(f,'w').write('\n'.join(o)+'\n</svg>\n')
