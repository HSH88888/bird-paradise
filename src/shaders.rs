//! 그래픽카드용 그림 코드 (GLSL)
pub const HEAD: &str = "#version 300 es
precision highp float;precision highp int;precision highp sampler2D;precision highp sampler2DShadow;
uniform vec4 uCam[3];uniform vec3 uEye;uniform vec4 uPrj;uniform vec3 uL;uniform vec4 uShC;uniform vec3 uShX;uniform vec3 uShY;uniform float uTime;
uniform vec3 uLi[4];uniform int uMode;uniform float uExp;uniform vec3 uSky[3];uniform vec3 uSd;uniform float uFar;uniform vec3 uGnd;
#define SUN uLi[0]
#define AU uLi[1]
#define AD uLi[2]
#define RIM uLi[3]
#define SZ 2300.
#define CL 4.4921875
vec3 view(vec3 p){vec4 q=vec4(p,1.);return vec3(dot(uCam[0],q),dot(uCam[1],q),dot(uCam[2],q));}
vec4 proj(vec3 v){return vec4(v.x*uPrj.x,v.y*uPrj.y,(v.z-.5)*1.00005-.5,v.z);}
vec3 amb(vec3 n){float u=n.y*.5+.5;return AU*u+AD*(1.-u);}
float vig(float k){vec2 q=gl_FRAG/uPrj.zw*2.-1.;return 1.-k*pow(clamp(q.x*q.x*.6+q.y*q.y*.5,0.,1.2),1.4);}
vec3 tone(vec3 x){x*=uExp*vig(.20);x=(x*(2.51*x+.03))/(x*(2.43*x+.59)+.14);return pow(clamp(x,0.,1.),vec3(1./2.2));}
vec3 shc(vec3 p){vec3 q=p-uShC.xyz;return vec3(dot(q,uShX)/uShC.w*.5+.5,dot(q,uShY)/uShC.w*.5+.5,.5-dot(q,uL)*.125);}
vec3 skyc(vec3 d){float t=max(d.y,0.);vec3 c=mix(uSky[1],uSky[0],pow(t,.55));float s=max(dot(d,uSd),0.);return c+uSky[2]*(.34*pow(s,5.)+.55*pow(s,48.))*(1.-.4*t);}
vec3 fog(vec3 c,vec3 p){vec3 d=p-uEye;float l=length(d);d/=l;float f=1.-exp(-pow(l/uFar*1.55,2.6));f=max(f,smoothstep(.86,1.04,l/uFar));return mix(c,skyc(vec3(d.x,max(d.y,0.)*.6+.004,d.z)),f);}
";
pub const DEFORM: &str = "
uniform sampler2D uT;uniform int uBo;uniform vec4 uDent[4];uniform vec3 uLean;uniform vec4 uFace;uniform vec4 uEyeC[2];uniform vec3 uBeakC;uniform float uHappy;
bool isBody(int p){return p==0||p>6;}
void frame(int part,float k,out vec4 a,out vec4 b,out vec4 c){int r=isBody(part)?0:part*17;int i=int(k);float f=k-float(i);int j=min(i+1,16);a=mix(texelFetch(uT,ivec2(uBo,r+i),0),texelFetch(uT,ivec2(uBo,r+j),0),f);b=mix(texelFetch(uT,ivec2(uBo+1,r+i),0),texelFetch(uT,ivec2(uBo+1,r+j),0),f);c=mix(texelFetch(uT,ivec2(uBo+2,r+i),0),texelFetch(uT,ivec2(uBo+2,r+j),0),f);}
void warp(int part,inout vec3 p,inout vec3 n){
 if(part==7||part==8){vec4 e=uEyeC[part-7];vec3 d=p-e.xyz;float c=e.w;d.y=d.y*(1.-.87*c)+uHappy*c*(.052-d.x*d.x*8.);d.z+=c*.012;p=e.xyz+d;}
 if(part==9){vec3 d=p-uBeakC;float y=d.y*.955-d.z*.296+.040;float o=uFace.x*clamp(d.z/.2+.35,0.,1.);p.y+=(y>0.?.55:-1.)*o*.105;p.z+=(y>0.?0.:-.03)*o;p=uBeakC+(p-uBeakC)*vec3(1.-.12*uFace.x,1.,1.+uFace.y*.12);}
 for(int i=0;i<4;i++){float w=uDent[i].w;if(abs(w)<.002)continue;vec3 d=p-uDent[i].xyz;float r2=.115,q=dot(d,d)/r2;float h=w*exp(-q);vec3 t=d-n*dot(d,n);p-=n*h*(1.-.42*q);n=normalize(n-t*2.*h/r2*.9);}
 float w=smoothstep(-.85,1.15,p.y);p.xz*=1.+uLean.z*exp(-(p.y+.25)*(p.y+.25)*4.);p.xz+=uLean.xy*w*w;p.y-=dot(uLean.xy,uLean.xy)*.22*w;}
";
pub const SHADOW_V: &str = "layout(location=0)in vec3 P;layout(location=1)in vec3 N;layout(location=3)in vec3 Q;
void main(){int part=int(Q.x+.5);vec3 p=P,n=N;if(isBody(part))warp(part,p,n);vec4 a,b,c;frame(part,Q.y,a,b,c);vec4 q=vec4(p,1.);vec3 s=shc(vec3(dot(a,q),dot(b,q),dot(c,q)));gl_Position=vec4(s*2.-1.,1.);}";
pub const SHADOW_F: &str = "void main(){}";
pub const MESH_V: &str = "layout(location=0)in vec3 P;layout(location=1)in vec3 N;layout(location=2)in vec3 C;layout(location=3)in vec3 Q;out vec3 vP,vN,vC;flat out int vM;
void main(){int part=int(Q.x+.5);vec3 p=P,n=N;if(isBody(part))warp(part,p,n);vec4 a,b,c;frame(part,Q.y,a,b,c);vec4 q=vec4(p,1.);vP=vec3(dot(a,q),dot(b,q),dot(c,q));vN=vec3(dot(a.xyz,n),dot(b.xyz,n),dot(c.xyz,n));vC=C;if(part==10)vC=mix(C,vec3(.86,.16,.13),uFace.z);if(part==9&&uFace.x>.08){vec3 d=P-uBeakC;float y=d.y*.955-d.z*.296+.040;vC=mix(C,vec3(.33,.05,.05),smoothstep(.022,.004,abs(y))*step(0.,d.z));}vM=int(Q.z+.5);gl_Position=proj(view(vP));}";
pub const MESH_F: &str = "in vec3 vP,vN,vC;flat in int vM;out vec4 o;uniform sampler2DShadow uS;
float box(float a,float b,float c,float d){return smoothstep(-.03,.03,c-abs(a))*smoothstep(-.03,.03,d-abs(b));}
void main(){vec3 n=normalize(vN),v=normalize(uEye-vP);float nl=dot(n,uL);vec3 k=vC;
 if(vM==1){float nv=max(dot(n,v),0.);float F=.045+.955*pow(1.-nv,5.);vec3 r=reflect(-v,n);vec3 e;if(uMode>0){e=r.y>0.?skyc(r)*1.1:mix(skyc(vec3(r.x,.02,r.z)),uGnd,smoothstep(0.,.35,-r.y))*.9;e+=SUN*(5.*smoothstep(.985,.993,dot(r,uL))+.4*pow(max(dot(r,uL),0.),30.));}else{e=r.y<0.?vec3(.62,.60,.57)*.75*smoothstep(-.05,.5,-r.y):vec3(.05,.045,.05);float a=atan(r.x,r.z)+.75,l=asin(clamp(r.y,-1.,1.))-.75;float w=box(a,l,.30,.26)*(1.-.9*step(.001,smoothstep(0.,.015,.02-abs(a))+smoothstep(0.,.015,.02-abs(l))));e+=vec3(1.,.97,.92)*7.*w;w=smoothstep(-.02,.02,.09-length(vec2(a-1.45,l+.15)));e+=vec3(1.,.8,.55)*4.*w;}k=e*F*1.6+k*(.02+.1*max(nl,0.));}
 else{vec3 s=shc(vP+n*.05);s.z-=.006;float sh=texture(uS,s);k*=SUN*max((nl+.25)/1.25,0.)*sh+amb(n);if(vM==0)k*=.72;}
 o=vec4(tone(k),1.);}";
pub const FUR_V: &str = "layout(location=0)in vec3 R;layout(location=1)in vec3 D;layout(location=2)in vec3 N;layout(location=3)in vec3 C;layout(location=4)in float K;out vec3 vC;uniform sampler2DShadow uS;uniform vec4 uBr[2];uniform vec3 uBrV;uniform float uWid;
void main(){int part=int(K/32.);float k=K-float(part)*32.;vec3 p=R,n=N,d=D;
 if(part==0){vec3 q=R-uBr[0].xyz;float g=uBr[0].w*exp(-dot(q,q)*14.);vec3 t=uBrV-N*dot(uBrV,N);d=mix(d,normalize(t+N*.25+1e-5)*length(D)*1.15,g);}
 vec3 tp=R+d;if(isBody(part)){vec3 n0=n;warp(part,p,n);vec3 n1=n0;vec3 dt=d;p=p;tp=p+d+(n-n0)*dot(d,n0);}
 vec4 a,b,c;frame(part,k,a,b,c);vec4 q=vec4(p,1.);vec3 r=vec3(dot(a,q),dot(b,q),dot(c,q));vec3 e=isBody(part)?tp-p:d;vec3 dd=vec3(dot(a.xyz,e),dot(b.xyz,e),dot(c.xyz,e));n=normalize(vec3(dot(a.xyz,n),dot(b.xyz,n),dot(c.xyz,n)));
 vec3 v=uEye-r;v=normalize(v);float nv=dot(n,v);if(nv<-.35){gl_Position=vec4(2.,2.,2.,1.);vC=vec3(0.);return;}
 int id=gl_VertexID;float t=id<2?0.:id<4?.55:1.;float sd=id==4?0.:(id&1)==0?-1.:1.;float L=length(dd);vec3 g=r+dd*.5+n*.18*L;float u=1.-t;vec3 w=u*u*r+2.*u*t*g+t*t*(r+dd);vec3 tg=2.*u*(g-r)+2.*t*(r+dd-g);
 vec4 h=proj(view(w)),h2=proj(view(w+tg*.02));vec2 s=normalize((h2.xy/h2.w-h.xy/h.w)*vec2(uPrj.y/uPrj.x,1.)+1e-7);float wd=max(uWid*uPrj.y/h.w*(1.-.55*t),1.1/uPrj.w);h.xy+=vec2(-s.y*uPrj.x/uPrj.y,s.x)*sd*wd*h.w*.5;gl_Position=h;
 vec3 hn=normalize(n+normalize(dd)*.55);float nl=dot(hn,uL);vec3 sc=shc(r+n*.07);sc.z-=.006;float sh=(textureLod(uS,sc,0.)+textureLod(uS,sc+vec3(.008,.004,0.),0.)+textureLod(uS,sc+vec3(-.004,.008,0.),0.))/3.;
 vec3 col=part==10?mix(C,vec3(.86,.16,.13),uFace.z):C;vec3 li=SUN*max((nl+.3)/1.3,0.)*sh+amb(hn);float bk=max(-dot(v,uL),0.),rm=1.-abs(nv);li+=RIM*rm*rm*(.25+1.3*bk*bk)*(.35+.65*sh)*(.35+.65*min(col.y*1.4,1.));col*=li;vC=col*mix(.60+.12*col.g,1.,t);}";
pub const FUR_F: &str = "in vec3 vC;out vec4 o;void main(){o=vec4(tone(vC),1.);}";
pub const FULL_V: &str = "out vec2 vX;void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2)*2.-1.;vX=p;gl_Position=vec4(p,.99999,1.);}";
pub const SKY_F: &str = "in vec2 vX;out vec4 o;uniform sampler2D uN;uniform float uStar;
void main(){vec3 d=normalize(uCam[0].xyz*vX.x/uPrj.x+uCam[1].xyz*vX.y/uPrj.y+uCam[2].xyz);vec3 k=skyc(d);float s=max(dot(d,uSd),0.);k+=uSky[2]*6.*smoothstep(.99965,.9998,s);
 if(d.y>.02){vec2 q=d.xz/(d.y+.12);float n=texture(uN,q*.045+uTime*.0004).r*.65+texture(uN,q*.13-uTime*.0006).g*.35;float c=smoothstep(.50,.74,n)*smoothstep(.02,.22,d.y)*.62;k=mix(k,uSky[1]*.55+SUN*.42,c);}
 if(uStar>0.&&d.y>0.){vec3 g=d*150.,c=floor(g);float h=fract(sin(dot(c,vec3(12.9,78.2,37.7)))*43758.5);if(h>.986){float q=length(fract(g)-.5);k+=vec3(.95,.97,1.)*uStar*(.5+.5*sin(uTime*(1.+h*3.)+h*900.))*smoothstep(.34,0.,q)*(.5+90.*(h-.986))*smoothstep(0.,.15,d.y);}}
 o=vec4(tone(k),1.);}";
pub const TER_V: &str = "layout(location=0)in vec3 A;layout(location=1)in vec4 B;out vec3 vP;uniform sampler2D uH;
void main(){ivec2 c=ivec2(B.xy+A.xy);float h=texelFetch(uH,min(c,ivec2(1024)),0).r;vP=vec3(vec2(c)*CL-SZ,0.).xzy;vP.y=h-A.z*B.z;gl_Position=proj(view(vP));}";
pub const TER_F: &str = "in vec3 vP;out vec4 o;uniform sampler2D uC,uNr,uN;uniform vec4 uBird;uniform float uLava;uniform vec4 uBl[12];uniform int uBln;vec2 tuv(vec2 p){return ((p/SZ+1.)*512.+.5)/1025.;}

void main(){vec2 uv=tuv(vP.xz);vec4 c=texture(uC,uv),q=texture(uNr,uv);vec3 n;n.xz=q.xy*2.-1.;n.y=sqrt(max(1.-dot(n.xz,n.xz),.02));float l=length(vP-uEye);
 float stp=smoothstep(.80,.62,n.y);vec2 pq=abs(n.x)>abs(n.z)?vec2(vP.z,vP.y):vec2(vP.x,vP.y);vec4 a=mix(texture(uN,vP.xz*.021),texture(uN,pq*.021),stp),b=mix(texture(uN,vP.xz*.13),texture(uN,pq*.13),stp),e=mix(texture(uN,vP.xz*.55),texture(uN,pq*.55),stp);float near=exp(-l*.012),mid=exp(-l*.0022);
 vec3 k=pow(c.rgb,vec3(2.2));float rock=smoothstep(.86,.70,n.y);
 float st=texture(uN,vec2((vP.x+vP.z)*.012,vP.y*.045)).r,st2=texture(uN,vec2((vP.x-vP.z)*.05,vP.y*.16)).g;
 float d=mix(1.+(a.r-.5)*.45*mid+(b.g-.5)*.55*mid+(e.b-.5)*.5*near,.80+.42*st*mid+.5*(st2-.5)*mid+.20*(1.-mid)+(e.b-.5)*.5*near,rock);k*=d;
 vec2 g=mix(vec2(texture(uN,(vP.xz+vec2(.9,0.))*.13).g-b.g,texture(uN,(vP.xz+vec2(0.,.9))*.13).g-b.g),vec2(texture(uN,(pq+vec2(.9,0.))*.13).g-b.g,texture(uN,(pq+vec2(0.,.9))*.13).g-b.g),stp)*mid;n=normalize(n-vec3(g.x,0.,g.y)*mix(1.4,3.,rock));
 float nl=max(dot(n,uL),0.),sh=q.a,h=max(vP.y,0.);
 float r=length(vP.xz-uBird.xz),w=.85+uBird.y*.03;sh*=1.-.72*exp(-r*r/(w*w))*exp(-uBird.y*.018);for(int i=0;i<uBln;i++){vec2 q=vP.xz-uBl[i].xy;sh*=1.-uBl[i].w*exp(-dot(q,q)/(uBl[i].z*uBl[i].z));}
 vec3 li=SUN*1.45*nl*sh+amb(n)*2.1*q.b;float lv=uLava*smoothstep(.45,.85,c.r-c.b);k=k*li;if(lv>0.)k=mix(k,vec3(3.4,.62,.05)*(.75+.5*b.r+.25*sin(uTime*1.3+vP.x*.05+vP.z*.04)),lv);o=vec4(tone(fog(k,vP)),1.);}";
pub const WAT_V: &str = "layout(location=0)in vec3 A;layout(location=1)in vec4 B;out vec3 vP;out float vW;uniform int uRiv;uniform sampler2D uH;
void main(){if(uRiv==0){vec2 p=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vP=vec3(uEye.x+p.x*9000.,0.,uEye.z+p.y*9000.);vW=1.;}else{ivec2 c=min(ivec2(B.xy+A.xy),ivec2(1024));vec2 h=texelFetch(uH,c,0).rg;vW=h.g>0.?1.:0.;vP=vec3(vec2(c)*CL-SZ,0.).xzy;vP.y=h.g>0.?h.g:h.r-4.;}gl_Position=proj(view(vP));}";
pub const WAT_F: &str = "in vec3 vP;in float vW;out vec4 o;uniform sampler2D uC,uNr,uN,uH;uniform int uRiv;uniform vec4 uBird;vec2 tuv(vec2 p){return ((p/SZ+1.)*512.+.5)/1025.;}
vec2 hw(vec2 p){vec2 u=clamp((p/SZ+1.)*512.,0.,1023.99);ivec2 i=ivec2(u);vec2 f=u-vec2(i);return mix(mix(texelFetch(uH,i,0).rg,texelFetch(uH,i+ivec2(1,0),0).rg,f.x),mix(texelFetch(uH,i+ivec2(0,1),0).rg,texelFetch(uH,i+ivec2(1,1),0).rg,f.x),f.y);}

void main(){if(vW<.02)discard;vec2 p=vP.xz;bool in_=max(abs(p.x),abs(p.y))<SZ-6.;float hb=in_?hw(p).r:-60.;float dp=max(vP.y-hb,0.);vec3 V=vP-uEye;float l=length(V);V/=l;float fd=1./(1.+l*.0035);
 vec3 fn=uRiv==1?normalize(cross(dFdx(vP),dFdy(vP))):vec3(0.,1.,0.);if(fn.y<0.)fn=-fn;float fall=smoothstep(.985,.86,fn.y);
 vec3 a=texture(uN,p*.017+uTime*vec2(.010,.006)).rgb-.5,b=texture(uN,p*.071-uTime*vec2(.017,.011)).rgb-.5,e=texture(uN,p*.0031+uTime*.0015).rgb-.5;vec2 g=(a.xy*.34+b.yx*.26*fd+e.xy*.22)*mix(.35,1.,fd)*(uRiv==1?.6:1.);vec3 n=normalize(vec3(g.x,1.,g.y));
 float c=max(-dot(V,n),.02),F=.02+.98*pow(1.-c,5.);vec3 r=reflect(V,n);r.y=abs(r.y)+.01;r=normalize(r);
 vec4 q=in_?texture(uNr,tuv(p)):vec4(.5,.5,1.,1.);vec3 gd=in_?pow(texture(uC,tuv(p+g*dp*1.5)).rgb,vec3(2.2)):vec3(.1);float lt=.35+.65*q.a;vec3 day=SUN*.62+AU*1.2;
 vec3 ex=exp(-dp*vec3(.33,.085,.062)*(uRiv==1?1.6:1.));vec3 deep=vec3(.010,.105,.180);vec3 k=(gd*ex*1.25+deep*(1.-ex))*day*lt*1.25;
 k=mix(k,skyc(r),clamp(F,0.,.9));float sp=max(dot(r,uSd),0.);k+=uSky[2]*(2.6*pow(sp,420.)+.35*pow(sp,40.))*q.a;
 float fo=0.;if(uRiv==0&&in_){float z=texture(uN,p*.012+uTime*.004).r;float wv=fract(dp*.16-uTime*.075+z*1.3);fo=smoothstep(.80,.97,wv)*(1.-smoothstep(1.2,7.,dp))*smoothstep(.36,.62,texture(uN,p*.06+uTime*.01).g);fo=max(fo,1.-smoothstep(.15,1.1,dp+.5*z));}
 else if(uRiv==1){float w=texture(uN,vec2(p.x+p.y,p.x-p.y)*.05+vec2(0.,uTime*.11)).g,w2=texture(uN,p*.16+vec2(uTime*.21,uTime*.13)).r;fo=fall*smoothstep(.30,.62,w*.5+w2*.5)*1.1+(1.-smoothstep(.1,.9,dp))*.55;}
 float br=length(p-uBird.xz);if(uBird.w>0.){fo=max(fo,uBird.w*smoothstep(.50,.72,texture(uN,p*.42-uTime*.09).g)*exp(-br*br*.10)*.8);}
 k=mix(k,day*(.62+.38*lt)*.82,clamp(fo,0.,.94));o=vec4(tone(fog(k,vP)),1.);}";
pub const TREE_V: &str = "layout(location=0)in vec3 P;layout(location=1)in vec3 N;layout(location=2)in vec2 Q;layout(location=3)in vec4 A;layout(location=4)in vec4 B;out vec3 vP,vN,vC,vO;flat out float vK;uniform sampler2D uNr;vec2 tuv(vec2 p){return ((p/SZ+1.)*512.+.5)/1025.;}

void main(){float c=cos(B.w),s=sin(B.w);vec3 p=P*A.w;p.xz=mat2(c,s,-s,c)*p.xz;vN=N;vN.xz=mat2(c,s,-s,c)*N.xz;float sw=min(p.y*.012,.25);p.x+=sin(uTime*1.3+A.x*.07+A.z*.05)*sw;p.z+=cos(uTime*1.1+A.z*.06)*sw;vP=A.xyz+p;vO=P*A.w+A.xyz*.37;
 float sh=smoothstep(.06,.42,textureLod(uNr,tuv(A.xz),3.5).a);vK=Q.y;vC=Q.y<.5?vec3(.085,.052,.034):Q.y>1.5?vec3(.80,.86,.93):B.rgb;vC*=Q.x;vN*=1.;gl_Position=proj(view(vP));vO.y+=0.;vC*=mix(vec3(.42,.47,.58),vec3(1.),sh);}";
pub const TREE_F: &str = "in vec3 vP,vN,vC,vO;flat in float vK;out vec4 o;uniform sampler2D uN;
void main(){vec3 n=normalize(vN),v=normalize(uEye-vP);vec3 w=abs(n)+.05;w/=w.x+w.y+w.z;float a=texture(uN,vO.xz*.19).g*w.y+texture(uN,vO.zy*.19).g*w.x+texture(uN,vO.xy*.19).g*w.z,b=texture(uN,vO.xz*.5).b*w.y+texture(uN,vO.zy*.5).b*w.x+texture(uN,vO.xy*.5).b*w.z;float d=length(uEye-vP);float m=exp(-d*.006);if(vK>.5)n=normalize(n+vec3(a-.5,b-.5,.5-a)*1.1*m);
 float nl=clamp((dot(n,uL)+.32)/1.32,0.,1.);vec3 k=vC*(1.+m*((a-.5)*.7+(b-.5)*.6));float rm=pow(1.-max(dot(n,v),0.),3.);k=k*(SUN*1.35*nl*nl+amb(n)*2.)+vC*RIM*rm*.30*step(.5,vK);o=vec4(tone(fog(k,vP)),1.);}";
pub const IMP_V: &str = "layout(location=3)in vec4 A;layout(location=4)in vec4 B;out vec2 vX;out vec3 vP;flat out vec3 vC;flat out float vK;uniform float uCon;uniform sampler2D uNr;vec2 tuv(vec2 p){return ((p/SZ+1.)*512.+.5)/1025.;}

void main(){vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vX=q;vK=uCon;vec3 c=A.xyz+vec3(0.,(uCon>1.5?5.4:uCon>.5?6.6:6.9)*A.w,0.);vec3 v=view(c);vP=c;v.xy+=q*A.w*(uCon>1.5?vec2(4.5,5.6):uCon>.5?vec2(3.5,6.8):vec2(4.9,4.9));float sh=smoothstep(.06,.42,textureLod(uNr,tuv(A.xz),3.5).a);vC=(uCon>.5&&uCon<1.5?mix(B.rgb,vec3(.80,.86,.93),.55):B.rgb)*mix(vec3(.42,.47,.58),vec3(1.),sh);gl_Position=proj(v);}";
pub const IMP_F: &str = "in vec2 vX;in vec3 vP;flat in vec3 vC;flat in float vK;out vec4 o;
void main(){vec3 n;float z;if(vK>1.5){vec2 q=(vX-vec2(0.,.42))/vec2(1.,.56);float r=length(q),a=atan(q.x,q.y);bool tr=abs(vX.x)<.055&&vX.y<.45;if(!tr&&r>.62+.38*cos(a*9.))discard;n=normalize(vec3(q.x*.7,.75,.5));if(tr){o=vec4(tone(fog(vec3(.13,.085,.05)*(SUN*.6+AU),vP)),1.);return;}}else if(vK>.5){float w=(1.-vX.y)*.5;if(abs(vX.x)>w)discard;n=normalize(vec3(vX.x/max(w,.05)*.9,.45,sqrt(max(1.-vX.x*vX.x/(w*w+.001),0.))));}else{float r=dot(vX,vX);if(r>1.)discard;n=vec3(vX,sqrt(1.-r));}
 n=uCam[0].xyz*n.x+uCam[1].xyz*n.y-uCam[2].xyz*n.z;float nl=clamp((dot(n,uL)+.32)/1.32,0.,1.);vec3 k=vC*(SUN*1.35*nl*nl+amb(n)*2.)*(.80+.2*vX.y);o=vec4(tone(fog(k,vP)),1.);}";
pub const GRASS_V: &str = "layout(location=0)in vec4 A;layout(location=1)in vec4 B;out vec3 vC;uniform sampler2D uC,uNr,uH;uniform vec4 uBird;uniform vec4 uFlo;vec2 tuv(vec2 p){return ((p/SZ+1.)*512.+.5)/1025.;}
vec2 hw(vec2 p){vec2 u=clamp((p/SZ+1.)*512.,0.,1023.99);ivec2 i=ivec2(u);vec2 f=u-vec2(i);return mix(mix(texelFetch(uH,i,0).rg,texelFetch(uH,i+ivec2(1,0),0).rg,f.x),mix(texelFetch(uH,i+ivec2(0,1),0).rg,texelFetch(uH,i+ivec2(1,1),0).rg,f.x),f.y);}

void main(){const float L=64.;vec2 p=mod(A.xy-uEye.xz,L)-L*.5+uEye.xz;float r=length(p-uEye.xz);vec4 c=texture(uC,tuv(p));vec2 h=hw(p);float fd=1.-smoothstep(L*.33,L*.49,r);if(max(abs(p.x),abs(p.y))>SZ-20.||fract(B.z*7.7)>c.a*1.15-.12||h.g>h.r||fd<=0.){gl_Position=vec4(2.,2.,2.,1.);vC=vec3(0.);return;}
 int id=gl_VertexID;float t=id<2?0.:id<4?.55:1.;float sd=id==4?0.:(id&1)==0?-1.:1.;float hh=A.z*fd;float reed=uFlo.w*step(13.6,h.r)*step(h.r,15.6);hh*=1.+reed*1.6;float fm=reed>0.?0.:uFlo.w*(1.-smoothstep(.72,1.02,length(p-uFlo.xy)/uFlo.z));hh*=1.-.30*fm;vec2 ln=vec2(cos(A.w),sin(A.w))*B.y+vec2(.16,.08)*sin(uTime*1.7+p.x*.35+p.y*.25)+vec2(.05,-.04)*sin(uTime*4.1+B.z*7.);vec2 e=p-uBird.xz;ln+=normalize(e+1e-4)*exp(-dot(e,e)*.12)*exp(-uBird.y*.25)*.8;
 vec3 w=vec3(p.x+ln.x*t*t,h.r+hh*t,p.y+ln.y*t*t);vec4 g=proj(view(w));bool fl=fract(B.z*3.31)>.93-.50*fm;float wd=max(.055*B.w*(fl&&t>.5?2.6+1.6*fm:1.+reed)*uPrj.y/g.w*(1.-.7*t),1.1/uPrj.w);g.x+=sd*wd*g.w*.5*uPrj.x/uPrj.y;gl_Position=g;
 vec4 q=texture(uNr,tuv(p));vec3 k=pow(c.rgb,vec3(2.2));k*=mix(.55,1.30,t)*B.x;if(fl&&t>.5){float z=fract(B.z*11.);k=z<.4?vec3(.85,.80,.72):z<.7?vec3(.90,.55,.10):vec3(.80,.24,.40);if(fm>.1){float w=fract(z*.55+.5*sin(p.x*.05+1.7)+.5*sin(p.y*.06)+2.);k=w<.26?vec3(.80,.12,.30):w<.46?vec3(.92,.58,.06):w<.62?vec3(.40,.17,.72):w<.78?vec3(.90,.84,.78):w<.9?vec3(.92,.32,.14):vec3(.90,.42,.60);}}else if(fm>0.)k=mix(k,vec3(.10,.22,.05)*mix(.6,1.5,t)*B.x,fm);if(reed>0.&&!fl)k=mix(vec3(.10,.17,.05),vec3(.42,.34,.14),t)*B.x;vC=fog(k*(SUN*1.25*q.a+AU*2.1*q.b),w);}";
pub const PROP_V: &str = "layout(location=0)in vec3 P;layout(location=1)in vec3 N;layout(location=2)in vec3 C;out vec3 vP,vN,vC,vO;uniform vec4 uM[3];
void main(){vec4 q=vec4(P,1.);vP=vec3(dot(uM[0],q),dot(uM[1],q),dot(uM[2],q));vN=vec3(dot(uM[0].xyz,N),dot(uM[1].xyz,N),dot(uM[2].xyz,N));vC=C;vO=P;gl_Position=proj(view(vP));}";
pub const PROP_F: &str = "in vec3 vP,vN,vC,vO;out vec4 o;uniform sampler2D uN;uniform vec4 uEm;
void main(){vec3 n=normalize(vN),v=normalize(uEye-vP);float b=texture(uN,vec2(atan(vO.x,vO.z)*1.4,vO.y*.022)).r,d=texture(uN,vec2(vO.x+vO.z,vO.y*.3)*.16).g;vec3 k=vC*mix(1.,(.45+.75*b)*(.70+.6*d),uEm.w);if(uEm.w>.5)n=normalize(n+vec3(b-.5,0.,d-.5)*.9);
 float nl=clamp((dot(n,uL)+.2)/1.2,0.,1.);float rm=pow(1.-max(dot(n,v),0.),3.);k=k*(SUN*1.3*nl+amb(n)*2.)+k*RIM*rm*.4+uEm.rgb*vC*(1.+rm*2.);o=vec4(tone(fog(k,vP)),1.);}";
pub const CLOUD_V: &str = "layout(location=0)in vec4 A;layout(location=1)in vec4 B;out vec2 vX,vS;out vec3 vP;out float vA;void main(){vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vX=q;vS=B.xy;vec3 c=A.xyz;c.x=mod(c.x+uTime*2.2+4200.,8400.)-4200.;vP=c;vec3 v=view(c);float d=length(v);vA=smoothstep(A.w*.45,A.w*1.6,d)*(1.-smoothstep(uFar*.8,uFar*1.0,d))*B.z;v.xy+=q*A.w*vec2(1.,B.w);gl_Position=vA<=.004?vec4(2.):proj(v);}";
pub const CLOUD_F: &str = "in vec2 vX,vS;in vec3 vP;in float vA;out vec4 o;uniform sampler2D uN;void main(){float r=length(vX);if(r>1.)discard;float n=texture(uN,vX*.16+vS).r*.7+texture(uN,vX*.42+vS.yx).g*.3;float a=smoothstep(1.,.25,r+(.5-n)*1.35);a*=vA*smoothstep(1.,.72,r);if(a<.01)discard;vec3 k=mix(uSky[1]*.55+AU*.8,SUN*.62+uSky[1]*.42,clamp(vX.y*.55+n*.75+.12,0.,1.));o=vec4(tone(fog(k,vP)),a*.92);}";
pub const BEAM_V: &str = "uniform vec4 uBm;uniform vec4 uBc;out vec2 vX;void main(){vec2 q=vec2(float(gl_VertexID&1)*2.-1.,float(gl_VertexID>>1));vX=q;vec3 v=view(uBm.xyz+vec3(0.,q.y*uBc.w,0.));v.x+=q.x*max(uBm.w,v.z*.006);gl_Position=proj(v);}";
pub const BEAM_F: &str = "uniform vec4 uBc;in vec2 vX;out vec4 o;void main(){float a=exp(-vX.x*vX.x*5.)*(1.-abs(vX.x))*pow(1.-vX.y,1.2)*smoothstep(0.,.02,vX.y)*(.75+.25*sin(uTime*2.5-vX.y*16.));o=vec4(uBc.rgb,a*.75);}";
pub const PART_V: &str = "layout(location=0)in vec4 A;layout(location=1)in vec4 B;layout(location=2)in vec4 C;out vec2 vX;out vec4 vC;flat out int vK;void main(){vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vX=q;vec3 v=view(A.xyz);float c=cos(B.x),s=sin(B.x);v.xy+=mat2(c,s,-s,c)*(q*vec2(B.z,1.))*A.w;vK=int(B.y+.5);vC=C;gl_Position=proj(v);}";
pub const PART_F: &str = "in vec2 vX;in vec4 vC;flat in int vK;out vec4 o;
float seg(vec2 p,vec2 a,vec2 b){vec2 q=b-a;return length(p-a-q*clamp(dot(p-a,q)/dot(q,q),0.,1.));}
void main(){vec2 p=vX;float d;
 if(vK==0){p=p*.62+vec2(0.,.54);p.x=abs(p.x);d=p.y+p.x>1.?length(p-vec2(.25,.75))-.3536:sqrt(min(dot(p-vec2(0.,1.),p-vec2(0.,1.)),dot(p-.5*max(p.x+p.y,0.),p-.5*max(p.x+p.y,0.))))*sign(p.x-p.y);}
 else if(vK==1){d=min(length((p-vec2(-.25,-.5))*vec2(.85,1.1))-.26,min(seg(p,vec2(-.02,-.45),vec2(-.02,.6))-.07,seg(p,vec2(-.02,.6),vec2(.45,.35))-.09));}
 else if(vK==6){d=length(p*vec2(1.35,1.))-.8+.18*smoothstep(.3,0.,abs(p.x))*smoothstep(.4,.9,p.y);}
 else if(vK==7){float a=atan(p.x,p.y),r=length(p);d=r-(.48+.30*abs(cos(a*2.5)));}
 else if(vK==8){vec2 q=abs(p);d=(pow(q.x+.001,.55)+pow(q.y+.001,.55)-.92)*.6;}
 else d=length(p)-.95;
 float w=fwidth(d)+.001;float a=vK==4?pow(clamp(-d,0.,1.),1.6):smoothstep(w,-w,d);if(a<=.003)discard;o=vec4(vC.rgb*(1.+.12*vX.y),a*vC.a);}";
