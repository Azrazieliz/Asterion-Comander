"""Original, deterministic synthetic layout panels, not external AI weights.
Fit, calibration and evaluation are generated with disjoint styling families.
All category labels describe the authored raster content; no runtime rules.
"""
import argparse, gzip, hashlib, json, math, random, struct, os
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import numpy as np
from sklearn.neural_network import MLPClassifier

GRID=20
LABELS=["bar_chart","line_chart","pie_chart","table","flow_diagram","form","list","tab_strip","modal_dialog","code_panel","image_gallery","other"]
FONTS=["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]
def render(kind,style,seed,w=None,h=None):
    rng=random.Random(seed)
    w=w or rng.randint(140,310);h=h or rng.randint(95,235)
    dark=rng.random()<.48
    b=(rng.randint(16,54),rng.randint(19,58),rng.randint(24,62)) if dark else tuple(rng.randint(218,255) for _ in range(3))
    fg=(235,235,240) if dark else (27,29,37)
    accent=(rng.randint(45,180),rng.randint(65,210),rng.randint(90,240))
    muted=tuple(int(a*.35+c*.65) for a,c in zip(fg,b))
    im=Image.new("RGB",(w,h),b);d=ImageDraw.Draw(im)
    pad=max(5,int(min(w,h)*rng.uniform(.055,.105)));left=pad;right=w-pad;top=pad;bottom=h-pad
    size=max(8,int(h*rng.uniform(.064,.103)))
    font=ImageFont.truetype(FONTS[(style+rng.randrange(2))%len(FONTS)],size)
    def label(x,y,n=5,col=fg):
        v="".join(rng.choice("ABCDEFGHJKLMNPRSTUVXYZabcdefghklmnoprstuvwx23456789") for _ in range(n))
        d.text((int(x),int(y)),v,font=font,fill=col,anchor="lt")
    def line(x1,y1,x2,y2,c=muted,n=1):d.line((int(x1),int(y1),int(x2),int(y2)),fill=c,width=max(1,int(n)))
    def rect(x1,y1,x2,y2,fill=None,outline=None,r=0,n=1):
        p=(int(x1),int(y1),int(x2),int(y2))
        if p[2]<=p[0] or p[3]<=p[1]:return
        if r:d.rounded_rectangle(p,radius=int(r),fill=fill,outline=outline,width=max(1,int(n)))
        else:d.rectangle(p,fill=fill,outline=outline,width=max(1,int(n)))
    # Some panel frames and header affordances occur in every class.
    if rng.random()<.35:rect(1,1,w-2,h-2,None,muted,style%3*3)
    if rng.random()<.45:label(left,top,rng.randint(4,9));top+=size+pad//2
    W=right-left;H=bottom-top
    if kind in ("bar_chart","line_chart"):
        x0=left+int(W*.13);y0=bottom-int(H*.08);x1=right;y1=top+int(H*.04)
        if rng.random()<.82:line(x0,y1,x0,y0,fg);line(x0,y0,x1,y0,fg)
        n=rng.randint(4,9)
        for k in range(1,rng.randint(3,5)):
            yy=y1+(y0-y1)*k/5
            if rng.random()<.85:line(x0,yy,x1,yy,muted)
        xs=[x0+(x1-x0)*(i+.5)/n for i in range(n)];ys=[y0-(y0-y1)*rng.uniform(.13,.96) for _ in xs]
        if kind=="bar_chart":
            bw=(x1-x0)/n*rng.uniform(.42,.85)
            for x,y in zip(xs,ys):rect(x-bw/2,y,x+bw/2,y0,accent if rng.random()<.7 else fg)
        else:
            d.line([(int(x),int(y)) for x,y in zip(xs,ys)],fill=accent,width=rng.randint(2,4))
            if style%3!=1:
                for x,y in zip(xs,ys):d.ellipse((int(x-2),int(y-2),int(x+2),int(y+2)),fill=fg)
    elif kind=="pie_chart":
        r=min(W*.30,H*.45);cx=left+W*(.38 if W>H else .5);cy=top+H*.5
        sectors=[rng.uniform(.5,2) for _ in range(rng.randint(3,7))];a=rng.randrange(360)
        for v in sectors:
            end=a+360*v/sum(sectors);c=tuple(rng.randint(55,225) for _ in range(3));d.pieslice((int(cx-r),int(cy-r),int(cx+r),int(cy+r)),int(a),int(end),fill=c);a=end
        if style%3==2:
            rr=r*.45;d.ellipse((int(cx-rr),int(cy-rr),int(cx+rr),int(cy+rr)),fill=b)
        if W>H*1.25:
            for k in range(min(5,len(sectors))):rect(left+W*.68,top+H*k/5,left+W*.74,top+H*k/5+size,accent);label(left+W*.78,top+H*k/5,3)
    elif kind=="table":
        rows=rng.randint(3,7);cols=rng.randint(3,6)
        for i in range(rows+1):
            yy=top+i*H/rows;line(left,yy,right,yy,muted if i not in (0,1,rows) else fg)
        for i in range(cols+1):
            xx=left+i*W/cols
            if style%3!=1 or i in (0,cols):line(xx,top,xx,bottom,muted)
        for y in range(rows):
            for x in range(cols):
                if rng.random()<.83:label(left+x*W/cols+3,top+y*H/rows+2,rng.randint(1,3))
    elif kind=="flow_diagram":
        n=rng.randint(3,6);pts=[(left+W*(.2 if i%2==0 else .7),top+H*(i+.5)/n) for i in range(n)]
        for (x,y),(xx,yy) in zip(pts,pts[1:]):
            line(x,y,xx,yy,accent,2);line(xx,yy,xx-5,yy-5,accent,2)
        for x,y in pts:
            nw=W*rng.uniform(.22,.38);nh=H/n*.64;rect(x-nw/2,y-nh/2,x+nw/2,y+nh/2,b,fg,style%3*3,2);label(x-nw/3,y-nh/3,3)
    elif kind=="form":
        n=rng.randint(3,5)
        for i in range(n):
            yy=top+(H/n)*i;label(left,yy,4);ry=yy+size+2
            rect(left,ry,right,yy+H/n-3,None,muted,style%4*2,2)
            if rng.random()<.7:label(left+5,ry+2,rng.randint(4,10),muted)
    elif kind=="list":
        n=rng.randint(4,8)
        for i in range(n):
            yy=top+i*H/n;rr=max(3,int(H/n*.22))
            if rng.random()<.7:d.ellipse((left,int(yy+2),left+rr*2,int(yy+2+rr*2)),fill=accent)
            label(left+rr*2+4,yy+2,rng.randint(5,11));line(left,yy+H/n-1,right,yy+H/n-1,muted)
    elif kind=="tab_strip":
        n=rng.randint(3,6);hh=H*rng.uniform(.24,.42)
        for i in range(n):
            x=left+i*W/n;label(x+3,top+hh/3,rng.randint(3,5))
            if style%3==1:rect(x+1,top+1,x+W/n-1,top+hh,None,muted,3)
        chosen=rng.randrange(n);line(left+chosen*W/n,top+hh,left+(chosen+1)*W/n,top+hh,accent,3)
        if rng.random()<.6:line(left,top+hh+3,right,top+hh+3,muted)
    elif kind=="modal_dialog":
        x=left+W*.10;y=top+H*.10;xx=right-W*.10;yy=bottom-H*.12
        rect(x,y,xx,yy,b,fg,style%3*4,2);label(x+pad,y+pad,6);line(x+pad,y+size+pad*2,xx-pad,y+size+pad*2,muted)
        for i in range(2):label(x+pad,y+size*2+pad*(i+2),rng.randint(7,12),muted)
        for i in range(2):
            bx=xx-pad-(i+1)*(xx-x)*.28;by=yy-pad-size*1.5;rect(bx,by,bx+(xx-x)*.24,yy-pad,accent if i==0 else None,muted,3);label(bx+4,by+2,3)
    elif kind=="code_panel":
        n=rng.randint(5,11)
        for i in range(n):
            yy=top+i*H/n;label(left,yy,2,muted)
            x=left+W*.12+rng.randrange(4)*W*.08
            for k in range(rng.randint(2,6)):
                length=rng.randint(2,5);label(x,yy,length,accent if k%2 else fg);x+=length*size*.58+4
                if x>right-size:break
    elif kind=="image_gallery":
        rows=rng.randint(2,3);cols=rng.randint(2,4);g=pad*.4
        for y in range(rows):
            for x in range(cols):
                l=left+x*W/cols;t=top+y*H/rows;rr=l+W/cols-g;bb=t+H/rows-g
                color=tuple(rng.randint(35,230) for _ in range(3));rect(l,t,rr,bb,color,muted,style%3*2)
                for k in range(3):
                    cx=rng.uniform(l,rr);cy=rng.uniform(t,bb);r=min(rr-l,bb-t)*rng.uniform(.1,.45)
                    d.ellipse((int(max(l,cx-r)),int(max(t,cy-r)),int(min(rr,cx+r)),int(min(bb,cy+r))),fill=tuple(rng.randint(35,230) for _ in range(3)))
    else:
        for i in range(rng.randint(1,9)):
            x=rng.uniform(left,right-8);y=rng.uniform(top,bottom-8);xx=min(right,x+rng.uniform(5,W*.52));yy=min(bottom,y+rng.uniform(5,H*.55))
            if rng.random()<.6:rect(x,y,xx,yy,None,accent if rng.random()<.5 else muted,rng.randrange(5))
            else:label(x,y,rng.randint(2,9))
    return im

def features(im):
    x=np.asarray(im,dtype=np.int32);h,w,_=x.shape
    gray=(77*x[:,:,0]+150*x[:,:,1]+29*x[:,:,2])>>8
    yy=np.minimum(h-1,((2*np.arange(GRID)+1)*h)//(GRID*2));xx=np.minimum(w-1,((2*np.arange(GRID)+1)*w)//(GRID*2))
    # Same exact pixel-centered feature math as Android; polarity invariant.
    samples=gray[np.ix_(yy,xx)].astype(np.float32)
    bg=float(np.median(np.concatenate([samples[0],samples[-1],samples[:,0],samples[:,-1]])))
    dev=np.abs(samples-bg);peak=max(16.,float(dev.max()));norm=dev/peak
    edge=np.zeros_like(norm);edge[:,1:]+=np.abs(norm[:,1:]-norm[:,:-1])*.5;edge[1:,:]+=np.abs(norm[1:,:]-norm[:-1,:])*.5
    return np.concatenate([norm.ravel(),edge.ravel(),[math.tanh(math.log(w/h)),float(norm.mean())]]).astype(np.float32)

def dataset(styles,n,seed):
    X=[];Y=[];sources=[]
    for style in styles:
        for k,kind in enumerate(LABELS):
            for i in range(n):
                ticket=seed+style*100000+k*1000+i
                X.append(features(render(kind,style,ticket)));Y.append(kind);sources.append(f"original-layout-family-{style}:{kind}:{i}")
    return np.asarray(X),np.asarray(Y),sources

def main():
    parser=argparse.ArgumentParser();parser.add_argument("out",type=Path);args=parser.parse_args();args.out.mkdir(parents=True,exist_ok=True)
    fit,yfit,_=dataset([0,1,2],150,17300);cal,ycal,_=dataset([3],100,62400);test,ytest,_=dataset([4,5],100,99000)
    model=MLPClassifier(hidden_layer_sizes=(64,32),activation="relu",solver="adam",alpha=.001,batch_size=128,learning_rate_init=.002,max_iter=75,random_state=129,early_stopping=True,validation_fraction=.10,n_iter_no_change=8)
    model.fit(fit,np.asarray([LABELS.index(y) for y in yfit],dtype=np.int32))
    cp=model.predict_proba(cal);tp=model.predict_proba(test);labels=[LABELS[int(k)] for k in model.classes_]
    pred=cp.argmax(axis=1);limits=[]
    for k,label in enumerate(labels):
        vals=cp[:,k];threshold=1.1
        for t in np.arange(.50,.995,.005):
            mask=(pred==k)&(vals>=t)
            if mask.sum()>=12 and np.mean(ycal[mask]==label)>=.95:threshold=float(t);break
        limits.append(threshold)
    ix=tp.argmax(axis=1);scores=tp[np.arange(len(tp)),ix];admitted=scores>=np.array(limits)[ix];correct=ytest==np.array(labels)[ix]
    counts={"fit":len(fit),"calibration":len(cal),"held":len(test),"admitted":int(admitted.sum()),"correct":int((admitted&correct).sum()),"wrong":int((admitted&~correct).sum()),"top1Correct":int(correct.sum())}
    counts["perClass"]={label:{"admitted":int((admitted&(ix==k)).sum()),"correct":int((admitted&(ix==k)&correct).sum())} for k,label in enumerate(labels)}
    out={"schema":"asterion.control.original-layout-network/1","grid":GRID,"labels":labels,"thresholds":limits,"fitFamilies":[0,1,2],"calibrationFamilies":[3],"heldFamilies":[4,5],"counts":counts,
         "weights":[w.astype(np.float32).tolist() for w in model.coefs_],"biases":[b.astype(np.float32).tolist() for b in model.intercepts_],"trainedFromScratch":True,"externalModelWeights":False,"generalVisualQualified":False}
    data=json.dumps(out,separators=(",",":")).encode()
    (args.out/"layout-model.json.gz").write_bytes(gzip.compress(data,mtime=0))
    print(json.dumps({**counts,"classes":labels,"thresholds":limits,"modelSha256":hashlib.sha256(data).hexdigest()},indent=2))
if __name__=="__main__":main()
