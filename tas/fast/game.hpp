#include <cstdio>
#include <cmath>
#include <cstring>
#include <vector>
#include <string>
#include <algorithm>
#include <cstdint>
#include <fstream>
#include <iostream>
using namespace std; typedef double D;
const D T=0.8008; static D XF,YF,SF,GF;
const int GROUND=1,WALL=2,OUT=3,TP=-6; enum{A_MOVE=1,A_WALK,A_FB,A_SHOOT};
enum{TILE_TOP=1,ALLOW_FALL=2,BORDER=4,SMALL=8,FALLSPOT=16,JUP=32,JDOWN=64,JLEFT=128,JRIGHT=256,TILE=512,CLL=1024,CLR=2048};
struct Tele{int cx,cy,len,vert;D X,Y;};
struct Level{int m[20][25];int fl[20][25];int fh[20][25];vector<Tele> tp;struct B{char k;int x,y;};vector<B> bads;int endrem=0;int px,py;
 int c(int x,int y)const{ if(x>=0&&x<20&&y>=0&&y<25){ if(y==0) return m[x][0]>0?WALL:0; return m[x][y];} if(y<0){ if(x<0||x>=20) return 0; return m[x][0]>0?WALL:0;} return OUT;}
 bool f(int x,int y,int g)const{return x>=0&&x<20&&y>=0&&y<25&&(fl[x][y]&g);}
 int wallH(int x,int y)const{int h=0;while(c(x,y-h)>0&&h<4)h++;return h>=4?-1:h;}
 int stepH(int x,int y)const{int h=0;while(c(x,y-h)<=0&&h<4)h++;h++;return h>=4?-1:h;}
 void parse(){ for(int y=0;y<25;y++)for(int x=0;x<20;x++) if(m[x][y]>0&&y>0&&m[x][y-1]>0) m[x][y]=WALL; memset(fl,0,sizeof fl);
  for(int y=0;y<25;y++)for(int x=0;x<20;x++){int F=0; if(c(x,y+1)==GROUND){F|=TILE_TOP; if(c(x,y-2)==GROUND&&c(x,y-3)<=0)F|=JUP;} if(c(x,y)==GROUND&&c(x,y-1)<=0)F|=TILE;
   auto sec=[&](int x,int y){ if(y>=25)return -1; if(m[x][y]==GROUND||m[x][y]==WALL) return -1; if(y>0&&(fl[x][y-1]&ALLOW_FALL)) return fh[x][y-1]-1; int i=y+1,h=0; while(i<25){ if(m[x][i]==GROUND) return h; i++;h++;} return -1;};
   int h=sec(x,y); fh[x][y]=h; if(h>=0)F|=ALLOW_FALL; if(c(x,y)==0&&c(x,y+1)==GROUND&&sec(x,y+2)>=0)F|=JDOWN;
   if(c(x,y+1)==GROUND&&(c(x-1,y+1)<=0||c(x+1,y+1)<=0))F|=BORDER; if(c(x,y+1)<=0&&(c(x-1,y+1)==GROUND||c(x+1,y+1)==GROUND))F|=FALLSPOT;
   if((F&BORDER)&&c(x-1,y+1)!=GROUND&&c(x+1,y+1)!=GROUND)F|=SMALL;
   if(F&TILE_TOP){int mh=1;for(int d=1;d<=5;d++){if(c(x,y-d)<=0)mh++;else break;} if(c(x-1,y)>0){int h=wallH(x-1,y);if(h>=0&&h<mh&&y-h>=0)F|=CLL;} if(c(x+1,y)>0){int h=wallH(x+1,y);if(h>=0&&h<mh&&y-h>=0)F|=CLR;}}
   if(F&FALLSPOT){int mh=1;for(int d=1;d<=5;d++){if(c(x,y-d)<=0)mh++;else{mh+=2;break;}} int h=stepH(x,y); if(h>=0&&h<mh){ if(c(x+1,y+1)==GROUND&&f(x,y-h,BORDER)&&f(x+1,y-h,FALLSPOT))F|=CLL; if(c(x-1,y+1)==GROUND&&f(x,y-h,BORDER)&&f(x-1,y-h,FALLSPOT))F|=CLR;}
    if(c(x+1,y+1)==GROUND&&c(x-2,y+1)==GROUND&&c(x-1,y)<=0)F|=JLEFT; if(c(x-1,y+1)==GROUND&&c(x+2,y+1)==GROUND&&c(x+1,y)<=0)F|=JRIGHT;}
   fl[x][y]=F;}
 }
};
static void load(Level&L,int n){ char p[200]; sprintf(p,"../../analysis/levels/%03d.txt",n); ifstream in(p); string s; vector<string> v; vector<int> rays; bool map=false; string k;
 while(getline(in,s)){ size_t q=s.find("<r name=\\\""); if(q!=string::npos){string r=s.substr(q+10); r=r.substr(0,r.find('\\')); rays.push_back(r=="warp"?-6:r=="blanc"?-1:r=="noir"?-2:r=="bleu"?-3:r=="vert"?-4:-5);} if(s.substr(0,5)=="CARTE"){map=true;continue;} if(map&&v.size()<25) v.push_back(s);}
 static const char*E[]={"","","","","","","","","","","C150,C230,C290,O190","P230,O150,P90,P290","C330,O190,P210","O250,C390,C30,P310","C150,C250,C170,C230"};
 for(int y=0;y<25;y++)for(int x=0;x<20;x++){char c=v[y][x]; L.m[x][y]=c=='#'?1:0; if((c=='A'||c=='B')) {int i=c-'A'; if(i<(int)rays.size()) L.m[x][y]=rays[i];}}
 // bads from the .lvl file
 sprintf(p,"../../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level%03d.lvl",n); ifstream g(p); while(getline(g,s)){ auto num=[&](const char*k){size_t q=s.find(k);return atof(s.c_str()+q+strlen(k));};
  size_t q=s.find("<bad id=\"bad_"); if(q!=string::npos){char c=toupper(s[q+13]); int x=num("\" x=\""),y=num("\" y=\""); L.bads.push_back({c,x,y}); if(L.m[x][y]==-3||L.m[x][y]==-4) if(n!=0&&v[y][x]==c) L.m[x][y]=0;} if(s.find("<player")!=string::npos){L.px=num("\" x=\"");L.py=num("\" y=\"");}}
 if(L.bads.empty()){fprintf(stderr,"no enemy found for level %d: run from tas/fast, after git submodule update --init --recursive\n",n);exit(1);}
 L.endrem=n==12;
 for(int y=0;y<25;y++)for(int x=0;x<20;x++) if(L.m[x][y]==TP){ if(x<19&&L.m[x+1][y]==TP){ if(x&&L.m[x-1][y]==TP)continue; int i=x;while(i<20&&L.m[i][y]==TP)i++; L.tp.push_back({x,y,i-x,0,x*20+10+(i-x)*10.,y*20+20.});} else if(L.m[x][y+1]==TP&&!(y&&L.m[x][y-1]==TP)&&!(x&&L.m[x-1][y]==TP)){int i=y;while(i<25&&L.m[x][i]==TP)i++; L.tp.push_back({x,y,i-y,1,x*20+10.,y*20+20+(i-y)*10.});}}
 L.parse(); }
struct E{ char k=0; /*I igor, b bomb, C O P B bads, s shot*/ D x=0,y=0,dx=0,dy=0,ox=0,oy=0,ff=1; bool alive=true,st=false,kill=false,fric=true,slide=true,hg=true,hw=true,skipG=true,skipGr=false,stop=false; int cx,cy,fcx,fcy,tele=-1;
 bool hn=false;D nx=0,ny=0,nd=0;int na=0; D life=0;
 // bomb
 int w=1;bool airk=true,exp=false,bounce=false; D lastkick=-99;
 // bad
 int id=0;D fz=0,kn=0,ytr=1e9,shoot=96;bool fr=false,kk=false,ffd=false,close=false;int anger=0;D sf=1;int dir=1;
 bool bad()const{return k=='C'||k=='O'||k=='P'||k=='B';}
 void uc(){cx=(int)floor(x/20);cy=(int)floor((y-10)/20);fcx=cx;fcy=(int)floor((y+10-10)/20);} };
struct In{int dir;bool up,bomb,down;};
struct Sim{ const Level*L; Level LL; bool own=false; E e[24];int n=0; uint32_t rng; bool clear=false,dead=false,out=false,shield=false; int f=0,igw=1; bool lb=false,ld=false,entering=true,knock=false; int nd=0; D tdeath[8]; D xdeath[8]; int nfz=0; bool log=false; int minb=0; int did[8];
 int rnd(int m){ rng^=rng<<13;rng^=rng>>17;rng^=rng<<5; return (int)((rng&0x7fffffff)%m);} 
 int left()const{int c=0;for(int i=1;i<n;i++)if(e[i].bad()&&e[i].alive)c++;return c;}
 D W(const E&a){return a.k=='I'?31:a.k=='b'?26:a.k=='s'?14:27;} D H(const E&a){return a.k=='I'?44:a.k=='b'?26:a.k=='s'?10:27;}
 bool hb(E&a,E&b){return a.x+W(a)/2>b.x-W(b)/2&&a.y>b.y-H(b)&&a.x-W(a)/2<b.x+W(b)/2&&a.y-H(a)<b.y;}
 void init(const Level*l,D x,D y,uint32_t s,bool sh){L=l;n=0;rng=s;shield=sh; E&I=e[n++];I=E();I.k='I';I.x=x;I.y=y;I.ff=1.1;I.uc(); for(auto&b:l->bads){E&q=e[n++];q=E();q.k=b.k;q.x=b.x*20+10;q.y=b.y*20+19;q.dir=rnd(2)*2-1;q.uc();q.id=n-2;} minb=n-1;}
 bool healthy(E&a){return !a.kill&&!a.fr&&!a.kk;} bool ready(E&a){return a.st&&!a.hn&&healthy(a);}
 void setN(E&a,D x,D y,D d,int ac){a.hn=true;a.nx=x;a.ny=y;a.nd=d;a.na=ac;}
 void walk(E&a){ D b=a.sf*2; if(!ready(a))return; setN(a,a.dir==-1?-b:b,0,0,A_MOVE);} void halt(E&a){if(!a.fr&&!a.kk)a.dx=0;a.dy=0;}
 void fallBack(E&a){a.dx=-a.dx;if(!a.fr&&!a.kk)a.dir=-a.dir;}
 void angerMore(E&a){a.anger=min(a.anger+1,3);a.sf=1+.7*a.anger;walk(a);if(ready(a)){halt(a);walk(a);}}
 void melt(E&a){a.hn=false;angerMore(a);a.fz=0;a.fr=false;a.slide=false;a.ff=1;walk(a);} void wake(E&a){a.hn=false;a.kn=0;a.kk=false;a.ff=1;walk(a);}
 void freeze(E&a){if(a.kill)return;if(a.kk)wake(a);a.ff=2.3;a.slide=true;a.fz=160;a.fr=true;a.skipGr=false;a.hn=false;nfz++;}
 void knockB(E&a,D t){if(a.fr)melt(a);a.ff=1.5;a.kn=t;a.kk=true;a.skipGr=false;a.hn=false;}
 void killHit(E&a,D dx){ if(a.kill)return; if(a.bad()){if(a.fr)melt(a);if(a.kk)wake(a);} else {dead=true;} a.dx=dx;a.dy=-10;a.hg=false;a.hw=false;a.kill=true;a.ff=1.75;a.hn=false; }
 void shock(E&b,E&a,D pw){ D d=hypot(a.x-b.x,a.y-b.y),r=1-d/60,an=atan2(a.y-b.y,a.x-b.x);a.dx=cos(an)*r*pw; if(a.st)a.dy=-5; else {a.dy+=sin(an)*r*pw;a.dy=max(a.dy,-10.);} a.st=false;}
 void explode(E&b){ if(b.exp)return; b.exp=true; int o=n; for(int i=1;i<o;i++){E&a=e[i]; if(!a.bad()||!a.alive)continue; if(hypot(a.x-b.x,a.y-b.y)>60||(b.st&&a.y>b.y+20))continue;
   if(b.w==1||b.w==4||b.w==5){freeze(a);shock(b,a,b.w==4?25:30); if(b.w==5&&a.dy<0){a.dy*=3;if(hypot(a.x-b.x,a.y-b.y)<=30){a.dx*=.5;a.dy*=2;}}}
   else if(b.w==2){killHit(a,0);shock(b,a,20);a.dy=-10-rnd(20);} else if(b.w==3){knockB(a,90);shock(b,a,20);a.dx*=.3;a.dy=-6;a.ytr=a.y+30;a.hg=false;}} b.alive=false; if(log)printf("  f%d boum type%d (%.0f,%.0f) st%d\n",f,b.w,b.x,b.y,b.st);}
 void hit1(E&a,E&b){ if(a.bad()){ if(b.k=='I'){ if(healthy(a)&&hypot(a.x-b.x,a.y-b.y)<=20&&!shield) killHit(b,b.x<a.x?-1:1);} else if(b.bad()&&a.fr&&!b.fr){D s=hypot(a.dx,a.dy); if(s>=4)killHit(b,a.dx); else if(s>=2)knockB(b,120);} }
  else if(a.k=='b'&&a.w==4&&b.bad()&&!a.exp) explode(a); else if(a.k=='s'&&b.k=='I'&&!shield) killHit(b,a.dx);}
 void checkHits(E&a){ for(int j=0;j<n;j++){E&b=e[j]; if(&b==&a||!b.alive||b.kill||a.kill||!a.alive)continue; int ex=abs(a.cx-b.cx); bool in=(a.cy==b.cy&&ex<=1)||(ex==0&&(a.cy==b.cy-1||(b.bad()&&a.cy==b.cy+1))); if(in&&hb(a,b)){hit1(a,b);hit1(b,a);} } }
 void physInfix(E&a){ checkHits(a); int id=L->c(a.cx,a.cy); if((a.k=='I'||a.k=='b')&&!a.kill){ if(id==TP){ int s=-1;for(int i=0;i<(int)L->tp.size();i++){auto&t=L->tp[i]; if(t.vert?(a.cx==t.cx&&a.cy>=t.cy&&a.cy<t.cy+t.len):(a.cy==t.cy&&a.cx>=t.cx&&a.cx<t.cx+t.len)){s=i;break;}} 
    if(s>=0&&s!=a.tele){ auto&S=L->tp[s]; int g=-1; bool rd=false; for(int i=0;i<(int)L->tp.size()&&g<0;i++){auto&t=L->tp[i]; if(i!=s&&t.vert==S.vert&&t.len==S.len&&(S.vert?t.cy==S.cy:t.cx==S.cx))g=i;}
      if(g<0){vector<int>c;for(int i=0;i<(int)L->tp.size();i++)if(i!=s&&L->tp[i].vert==S.vert&&L->tp[i].len==S.len)c.push_back(i); if(c.size()){g=c[rnd(c.size())];rd=c.size()>1;}} if(g<0){vector<int>c;for(int i=0;i<(int)L->tp.size();i++)if(i!=s)c.push_back(i);rd=true;if(c.size())g=c[rnd(c.size())];}
      if(g>=0){auto&t=L->tp[g]; if(!t.vert){a.x=rd?t.X-10:t.X+a.cx*20+10-S.X;a.y=t.Y;} else {a.x=t.X;a.y=rd?t.Y:t.Y+a.cy*20+20-S.Y;} a.y-=1;a.uc();a.stop=true;a.tele=g;if(a.k=='I'){a.dx=a.dy=0;}} } } else a.tele=-1; }
  if(a.k=='I'&&id<0&&id>TP) igw=-id; }
 void jump(E&a,D x,D y,D d){halt(a);setN(a,x,y,d,A_MOVE);}
 void checkClimb(E&a){ int cl=a.k=='P'?1:4; D ch=1000; bool P=a.close; E&I=e[0]; int d=abs(I.cy-a.cy); bool g=d>=3||((I.cx<a.cx&&a.dx<0)||(I.cx>a.cx&&a.dx>0)); bool sw=L->f(a.cx,a.cy,CLL|CLR)&&L->f(a.cx,a.cy,SMALL); bool ok=ready(a)&&(sw||(P?(g&&rnd(1000)<ch*5):rnd(1000)<ch)); if(!ok)return;
  static const D V[]={11,14,19}; for(int s=-1;s<=1;s+=2) if(a.dx*s>0&&L->f(a.cx,a.cy,s<0?CLL:CLR)){ bool tt=L->f(a.cx,a.cy,TILE_TOP); int h=tt?L->wallH(a.cx+s,a.cy):L->stepH(a.cx,a.cy); if(h>=1&&h<=cl){ D w=h>1?32:0; if(tt)jump(a,s*2.2,-V[h-1],w); else {jump(a,s*1.3,-V[h-1],w);a.x=a.ox;} a.stop=true;} else if(h<1) {a.stop=true;} } }
 bool decFall(E&a){ E&I=e[0]; int d=I.cy-a.cy,fa=(a.cx>=0&&a.cx<20&&a.cy>=0&&a.cy<25)?L->fh[a.cx][a.cy]:-1; if(a.close)return fa>0&&d>0&&fa<=d+3; return rnd(1000)<(a.k=='P'?200:50);}
 void onFall(E&a){ bool J=a.k!='C',F=a.k=='P'||a.k=='B'; if(J&&ready(a)){ if(F&&decFall(a)&&L->f(a.cx,a.cy,ALLOW_FALL))a.ffd=true; if(F&&(L->f(a.cx,a.cy+1,CLL|CLR)))a.ffd=true;
   if(!a.ffd){ if(a.dx<0&&L->f(a.cx,a.cy,JLEFT)){jump(a,-5.5,-8.5,0);a.x=a.cx*20+10+9;a.y=a.cy*20+20;} if(a.dx>0&&L->f(a.cx,a.cy,JRIGHT)){jump(a,5.5,-8.5,0);a.x=a.cx*20+10-11;a.y=a.cy*20+20;} if(F)checkClimb(a);} }
  if(!ready(a))return; int ocx=floor(a.ox/20),ocy=floor((a.oy-10)/20); if(L->f(ocx,ocy,SMALL)&&L->f(a.cx,a.cy,ALLOW_FALL)){halt(a);return;}
  if(F){ if(decFall(a)&&L->f(a.cx,a.cy,ALLOW_FALL))a.ffd=true; if(a.ffd){a.ffd=false;halt(a);return;} } a.x=a.ox;a.y=a.oy;fallBack(a);}
 void infix(E&a){ if(a.bad()){ if(a.st&&L->f(a.cx,a.cy,FALLSPOT)){onFall(a);a.stop=true;} else physInfix(a);
    if(a.k=='P'||a.k=='B'){ a.uc(); E&I=e[0]; D cu=a.k=='P'?30:50; bool dd= a.close?(I.cy<a.cy&&rnd(1000)<cu*5&&ready(a)):(rnd(1000)<cu&&ready(a)); if(dd&&L->f(a.cx,a.cy,JUP)){jump(a,0,-19,32);a.stop=true;} if(a.k=='B'){ dd=a.close?(I.cy>a.cy&&rnd(1000)<cu*5&&ready(a)):(rnd(1000)<cu&&ready(a)); if(dd&&L->f(a.cx,a.cy,JDOWN)){jump(a,0,-6.5,32);a.skipGr=true;a.stop=true;} } } }
  else physInfix(a);}
 void hitWall(E&a){ if(a.bad()){ if(a.k=='P'||a.k=='B')checkClimb(a); if(!a.stop&&L->c(a.cx,a.cy)!=WALL&&(!healthy(a)||a.st))fallBack(a);} else a.dx=0; }
 void hitGround(E&a){ D b=.5*fabs(a.dy); if(a.k=='b'&&a.bounce&&b>=2){setN(a,a.dx,-b,0,A_MOVE);a.skipG=true;} a.st=true;a.dy=0;a.y=floor((a.y-10)/20)*20+20;a.uc(); int g=0;while(L->c(a.cx,a.cy)==GROUND&&g++<25){a.y-=20;a.uc();} if(a.bad()){halt(a);walk(a);} if(a.k=='b'&&a.w==4&&a.bounce)explode(a);}
 void onNext(E&a){ if(a.na==A_WALK){a.hn=false;walk(a);if(!a.hn)return;} if(a.na==A_MOVE){a.dx=a.nx;a.dy=a.ny;if(a.dy!=0)a.st=false;a.hn=false;return;} if(a.na==A_SHOOT){setN(a,0,0,12,A_WALK);halt(a);if(n<23){E&s=e[n++];s=E();s.k='s';s.x=a.x;s.y=a.y-1;s.dx=5*a.dir;s.hg=s.hw=false;s.fric=false;s.uc();}} }
 void phys(E&a){ a.uc(); if(a.st&&(a.dy!=0||L->c(a.fcx,a.fcy)!=GROUND))a.st=false;
  if(a.k=='s'){ a.x+=a.dx*T;int ocx=a.cx;a.uc();if(ocx!=a.cx)checkHits(a);if(a.x<-20||a.x>420)a.alive=false;return;}
  if(a.dx!=0||a.dy!=0||!a.st){ if(!a.skipG&&!a.st) a.dy+=(a.dy<0?1.:a.ff*.9)*T; a.skipG=false; D tx=a.dx*T,ty=a.dy*T;int tot=max(ceil(fabs(tx)/20),ceil(fabs(ty)/20)); D sx=tot?tx/tot:0,sy=tot?ty/tot:0; int s=0;
   while(!a.stop&&s<tot){ int ocx=a.cx,ocy=a.cy; D ox=a.x,oy=a.y;a.ox=ox;a.oy=oy;a.x+=sx;a.y+=sy;a.uc(); int ory=(int)floor((oy-10)/20);
    if(a.hw){ if((a.dx>0&&L->c((int)floor((ox+10)/20),ory)>0)||(a.dx<0&&L->c((int)floor((ox-10)/20),ory)>0)){a.x=ox;sx=0;a.uc();hitWall(a);} }
    if(a.x<10||a.x>=390||(a.hw&&L->c(a.cx,ory)>0)){a.x=ox;sx=0;a.uc();hitWall(a);}
    if(a.hw&&sy>0&&!a.kill){ if(L->c((int)floor(ox/20),(int)floor(oy/20))!=WALL&&L->c(a.fcx,a.fcy)==WALL){a.x=ox;sx=0;a.uc();hitWall(a);} }
    if(a.hg&&sy>=0){ if(L->c((int)floor(ox/20),(int)floor(oy/20))!=GROUND&&L->c(a.fcx,a.fcy)==GROUND&&L->f(a.fcx,a.fcy,TILE)){ if(a.skipGr)a.skipGr=false; else {sy=0;hitGround(a);if(!a.alive)return;a.uc();} } }
    if(ocx!=a.cx||ocy!=a.cy){ bool p=false; if(a.hg&&ocy<a.cy&&(a.k=='I'||a.k=='b'||a.fr||a.kk)&&L->c(ocx,ocy)<=0&&a.dy>0&&L->c(a.cx,a.cy)>0&&a.cy<25){a.x=ocx*20+10;a.y=ocy*20+20;sy=0;a.uc();hitGround(a);if(!a.alive)return;p=true;}
     if(a.hg&&a.dy>=0&&ocx!=a.cx&&ocy!=a.cy&&L->c(ocx,ocy)<=0&&L->c(a.cx,a.cy)==GROUND){a.x=ocx*20+10;a.y=ocy*20+20;sx=0;a.uc();hitWall(a);p=true;}
     if(!p){infix(a);if(!a.alive)return;a.uc();} }
    s++; } }
  a.stop=false; if(a.bad())a.fric=!ready(a);
  if(a.fric){ if(a.slide&&a.st&&a.k!='b')a.dx*=SF; else {a.dx*=XF;a.dy*=YF;} } if(fabs(a.dx)<=.2)a.dx=0;if(fabs(a.dy)<=.2)a.dy=0;
  if(a.y>=550){ if(a.k=='I'){ if(clear)out=true; else dead=true;} else {a.alive=false; if(a.bad()){ if(log)printf("  f%d mort %c#%d x=%.0f\n",f,a.k,a.id,a.x); if(nd<8){tdeath[nd]=f;did[nd]=a.id;xdeath[nd++]=a.x;}}} } }
 void kick(E&b,bool up){ E&I=e[0]; if(f*1.0-b.lastkick<=2.5)return; if(!(b.airk||b.st)||b.exp)return; if(!up){b.dx=I.dir*3.5; if(I.dir<0&&L->f(I.cx,I.cy,CLL)&&L->wallH(I.cx-1,I.cy)>=0&&L->wallH(I.cx-1,I.cy)<=1){b.y-=11;b.uc();} if(I.dir>0&&L->f(I.cx,I.cy,CLR)&&L->wallH(I.cx+1,I.cy)>=0&&L->wallH(I.cx+1,I.cy)<=1){b.y-=11;b.uc();} b.dy=-7.4;if(!b.st)b.airk=false;b.hn=false;b.bounce=true;} else {b.dx*=2;if(fabs(b.dx)<=1.5)b.dx=.5*I.dir;b.dy=-18;b.hn=false;if(!b.st)b.airk=false;b.st=false;b.bounce=true;} b.lastkick=f;}
 int bombs(){int c=0;for(int i=1;i<n;i++)if(e[i].k=='b'&&e[i].alive&&!e[i].exp)c++;return c;}
 void ctrl(In k){ E&I=e[0]; if(!k.bomb)lb=false; if(!k.down)ld=false; if(k.dir<0){I.dx=-6.88;I.dir=-1;} if(k.dir>0){I.dx=6.88;I.dir=1;} if(!k.dir)I.dx*=GF*.8; if(I.st&&k.up)I.dy=-18.7;
  D ds=I.st?20:30; if(k.bomb&&!lb){lb=true; int m=0;for(int i=1;i<n;i++)if(e[i].k=='b'&&e[i].alive&&hypot(e[i].x-I.x,e[i].y-I.y)<=ds)m++; if(!m){ if(bombs()<2&&n<23){ E&b=e[n++];b=E();b.k='b';b.w=igw;b.x=I.x;b.y=I.y-1;b.slide=false;static const D du[]={0,45,100,45,200,38};b.life=du[igw];b.uc(); if(!I.st){ if(I.dy>0||fabs(I.dy)<7)I.dy=-7; kick(b,false);} } } else for(int i=1;i<n;i++)if(e[i].k=='b'&&e[i].alive&&hypot(e[i].x-I.x,e[i].y-I.y)<=ds)kick(e[i],false); }
  else if(k.down&&!ld){ld=true;for(int i=1;i<n;i++)if(e[i].k=='b'&&e[i].alive&&hypot(e[i].x-I.x,e[i].y-I.y)<=ds)kick(e[i],true);} }
 void compact(){int j=0;for(int i=0;i<n;i++)if(i==0||e[i].alive){if(i!=j)e[j]=e[i];j++;}n=j;}
 void step(In k){ f++; for(int i=0;i<n&&!dead&&!out;i++){E&a=e[i]; if(!a.alive)continue; if(i==0){ if(!a.kill&&!entering)ctrl(k); if(entering&&a.cy>=0)entering=false; phys(a);continue;}
   if(a.bad()){ a.ffd=false; if(a.k=='P'){if(a.shoot>0)a.shoot-=T;if(a.shoot<=0&&ready(a)&&rnd(1000)<20){setN(a,a.dx,a.dy,20,A_SHOOT);halt(a);}} a.close=healthy(a)&&hypot(e[0].x-a.x,e[0].y-a.y)<=110*(a.anger+1); if(a.fz>0){a.fz-=T;if(a.fz<=0)melt(a);} if(a.kn>0){a.kn-=T;if(a.kn<=0)wake(a);} }
   if(a.hn){a.nd-=T;if(a.nd<=0)onNext(a);} if(a.k=='b'){a.life-=T;if(a.life<=0){explode(a);continue;}} phys(a); if(a.bad()){ if(a.x<10)a.x=10;if(a.x>=390)a.x=389; if(a.ytr<1e8&&!a.kill&&a.y>=a.ytr){a.hg=true;a.ytr=1e9;}} }
  if(dead)return; compact(); if(!clear&&left()==0){clear=true; if(L->endrem){LL=*L;for(int x=8;x<=9;x++){LL.m[x][21]=0; if(LL.m[x][22]==WALL)LL.m[x][22]=GROUND;LL.fl[x][21]&=~TILE;} L=&LL;own=true;}} for(int i=1;i<n;i++)if(e[i].bad()&&e[i].anger==0)angerMore(e[i]); }
};
static void consts(){XF=pow(.93,T);YF=pow(.86,T);SF=pow(.97,T);GF=pow(.7,T);}
