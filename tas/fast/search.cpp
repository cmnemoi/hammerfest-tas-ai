#include "game.hpp"
#include <chrono>
#include <map>
static uint64_t z; static inline uint32_t R(){z^=z<<13;z^=z>>7;z^=z<<17;return z>>16;} static int R(int m){return R()%m;} static D U(){return R()/4294967296.;}
const int H=330; struct G{signed char d[H];bool u[H],b[H],dn[H];int x;uint32_t seed;};
Level L;int lvl;D fx=-1;int horizon=H; D T0; const char*DR=getenv("DIRS");
struct Res{D c;int f;D ex;};
void start(const G&g,Sim&s,bool log){ s=Sim(); s.log=log; if(lvl==10){s.init(&L,70,139.634,g.seed,true);s.entering=false;s.e[0].dy=.702;s.e[0].skipG=false;} else s.init(&L,g.x,-201,g.seed,false); if(DR)for(int i=0;i<(int)strlen(DR);i++)s.e[1+i].dir=DR[i]=='+'?1:-1;}
Res ev(const G&g,Sim&s,bool log=false){ start(g,s,log);
 for(int i=0;i<horizon;i++){ s.step({g.d[i],g.u[i],g.b[i],g.dn[i]}); if(s.dead||s.out)break; }
 if(s.out)return {(D)s.f,s.f,s.e[0].x}; D c=1000; for(int i=0;i<s.nd;i++)c+=.3*s.tdeath[i]; for(int i=1;i<s.n;i++)if(s.e[i].bad()){E&a=s.e[i]; c+= a.kill?120: a.fr?420-.3*a.y: 600; if(!a.kill){D m=1e9;for(int j=0;j<s.n;j++)if(j==0||s.e[j].k=='b')m=min(m,hypot(s.e[j].x-a.x,s.e[j].y-a.y));c+=.2*min(m,400.);}} c-=3*min(s.nfz,6);
 if(s.dead)c+=150+.6*(horizon-s.f); else if(s.clear)c+=.2*(550-s.e[0].y); return {c,0,0}; }
void rndg(G&g){memset(&g,0,sizeof g);int i=0;while(i<H){int l=3+R(40);int d=R(5);d=d<2?-1:d<4?1:0;for(int j=i;j<i+l&&j<H;j++)g.d[j]=d;i+=l;} int m=3+R(6);while(m--){int t=(lvl==10?0:40)+R(200);int l=2+R(2);for(int j=t;j<t+l&&j<H;j++)g.b[j]=1;} m=R(4);while(m--){int t=50+R(200),l=1+R(8);for(int j=t;j<t+l&&j<H;j++)g.u[j]=1;} g.x=fx>0?fx:10+R(379);g.seed=R()|1;}
void mut(G&g,int last){ int k=1+R(3); int lim=max(60,min(H-1,last+5)); int lo=lvl==10?0:40; while(k--){ int t=lo+R(lim-lo); switch(R(11)){
  case 0:case 1:case 2:{int l=1+R(R(2)?8:40);int d=R(3)-1;for(int j=t;j<t+l&&j<H;j++)g.d[j]=d;break;}
  case 3:{int l=2+R(2);for(int j=t;j<t+l&&j<H;j++)g.b[j]=1;break;}
  case 4:{while(t<H&&!g.b[t])t++;while(t<H&&g.b[t])g.b[t++]=0;break;}
  case 5:case 6:{while(t<H&&!g.b[t])t++; int a=t;while(t<H&&g.b[t])g.b[t++]=0; int l=min(t-a,3);if(l<2)l=2; int na=a+R(17)-8; if(a<H)for(int j=max(0,na);j<na+l&&j<H;j++)g.b[j]=1;break;}
  case 7:{int l=1+R(6);bool v=R(3)>0;if(!v)l=20;for(int j=t;j<t+l&&j<H;j++)g.u[j]=v;break;}
  case 8:{int s=1+R(6),w=H-t-s; if(w<=0)break; if(R(2)){memmove(g.d+t,g.d+t+s,w);memmove(g.u+t,g.u+t+s,w);memmove(g.b+t,g.b+t+s,w);memmove(g.dn+t,g.dn+t+s,w);} else {memmove(g.d+t+s,g.d+t,w);memmove(g.u+t+s,g.u+t,w);memmove(g.b+t+s,g.b+t,w);memmove(g.dn+t+s,g.dn+t,w);} break;}
  case 9:{if(R(3)==0){int l=2;bool v=R(2);if(!v)l=30;for(int j=t;j<t+l&&j<H;j++)g.dn[j]=v;}break;}
  case 10:{if(fx<=0&&R(2)){g.x+=R(41)-20;g.x=min(389,max(10,g.x));}break;} } } }
D tim(D f){return lvl==10?f/40+1.44:(66+f)/40;}
G simp(G g){ Sim s; D c=ev(g,s).c; for(int rep=0;rep<2;rep++){ for(auto arr:{g.b,g.dn,g.u}){ for(int i=0;i<H;i++)if(arr[i]&&(i==0||!arr[i-1])){int j=i;while(j<H&&arr[j])j++; bool sv[H];memcpy(sv,arr,H);memset(arr+i,0,j-i); if(ev(g,s).c>c+.01)memcpy(arr,sv,H);} }
  for(int i=0;i<H;){int j=i;while(j<H&&g.d[j]==g.d[i])j++; if(j-i<H){ for(int v:{i?(int)g.d[i-1]:0,j<H?(int)g.d[j]:0,0}){ G o=g;memset(g.d+i,v,j-i); if(ev(g,s).c>c+.01)g=o; else break;} } i=j;} } return g;}
void trace(const G&g){ Sim s; ev(g,s); int f=s.f; printf("  entree x=%d (col %d) sortie f=%d t=%.2f x=%.0f | ordre morts:",lvl==10?70:g.x,lvl==10?3:g.x/20,f,tim(f),s.e[0].x); for(int i=0;i<s.nd;i++)printf(" #%d@%.2f",s.did[i],tim(s.tdeath[i])); puts("");
 start(g,s,true); printf("  touches:"); {int i=0;while(i<f){auto k=[&](int j){return (g.d[j]+1)|(g.u[j]<<2)|(g.b[j]<<3)|(g.dn[j]<<4);};int j=i;while(j<f&&k(j)==k(i))j++;string q;if(g.d[i]<0)q+='L';if(g.d[i]>0)q+='R';if(g.u[i])q+='U';if(g.b[i])q+='S';if(g.dn[i])q+='D';if(q.empty())q="-";printf(" %s%d",q.c_str(),j-i);i=j;}puts("");}
 printf("  dirs:");for(int i=1;i<s.n;i++)printf(" #%d%c(col%d,r%d)%+d",i-1,s.e[i].k,L.bads[i-1].x,L.bads[i-1].y,s.e[i].dir);puts("");
 for(int i=0;i<horizon&&!s.out&&!s.dead;i++){ In k{g.d[i],g.u[i],g.b[i],g.dn[i]}; bool pb=k.bomb&&!s.lb,press=pb||(k.down&&!s.ld&&!k.bomb),ent=s.entering; int bb=s.bombs(); int st0=s.e[0].st; s.step(k); if(press&&!ent)printf("  f%d t%.2f %s Igor(%.0f,%.0f)c%d,%d sol%d dir%d arme%d %s\n",s.f,tim(s.f),pb?"BOMBE":"BAS",s.e[0].x,s.e[0].y,s.e[0].cx,s.e[0].cy,st0,s.e[0].dir,s.igw,s.bombs()>bb?"pose":"kick/rien");
  if(s.f%12==0&&(s.f>44||lvl==10)){printf("    f%d t%.2f I %.0f,%.0f",s.f,tim(s.f),s.e[0].x,s.e[0].y);for(int q=1;q<s.n;q++)if(s.e[q].k!='s')printf(" |%c%s %.0f,%.0f",s.e[q].k,s.e[q].fr?"*":s.e[q].kk?"~":s.e[q].kill?"+":"",s.e[q].x,s.e[q].y);puts("");} } }
int main(int c,char**v){ consts(); lvl=atoi(v[1]);D secs=atof(v[2]);z=atoi(v[3])*7919LL*104729+12345; fx=c>4?atof(v[4]):-1; load(L,lvl); int NS=c>5?atoi(v[5]):40; bool verb=c>6; Sim s; auto t0=chrono::steady_clock::now(); auto el=[&]{return chrono::duration<D>(chrono::steady_clock::now()-t0).count();};
 for(int i=0;i<50;i++)R();
 struct I{G g,b;D c,bc;int f;}; vector<I> is(NS); for(auto&i:is){rndg(i.g);auto r=ev(i.g,s);i.c=i.bc=r.c;i.b=i.g;i.f=r.f?r.f:H;} long n=0; int rounds=6; 
 for(int r=0;r<rounds;r++){ D bud=secs/rounds/is.size(); for(auto&i:is){ D ts=el(); while(el()-ts<bud){ D p=(el()-ts)/bud; D temp=(i.bc<1000?8:60)*pow(.5,r)*(1-p)+.3; for(int q=0;q<20;q++){ G g=i.g; mut(g,i.f); auto e=ev(g,s);n++; if(e.c<=i.c||U()<exp((i.c-e.c)/temp)){i.g=g;i.c=e.c;i.f=e.f?e.f:H;} if(e.c<i.bc){i.bc=e.c;i.b=g;} } } i.g=i.b;i.c=i.bc; }
  sort(is.begin(),is.end(),[](const I&a,const I&b){return a.bc<b.bc;}); printf("# tour %d:",r);for(int j=0;j<(int)min<size_t>(10,is.size());j++)printf(is[j].bc<1000?" %.2f":" -",tim(is[j].bc));printf(" | finis %d/%d\n",(int)count_if(is.begin(),is.end(),[](const I&a){return a.bc<1000;}),(int)is.size()); if(r<rounds-1)is.resize(max<size_t>(3,is.size()/2)); }
 for(auto&i:is)if(i.bc<1000)i.b=simp(i.b);
 printf("L%d n=%ld best t=%.2f\n",lvl,n,tim(is[0].bc)); trace(is[0].b); if(verb){for(size_t j=1;j<is.size()&&is[j].bc<1000;j++){printf(" --- solution %zu\n",j+1);trace(is[j].b);}} char p[99];sprintf(p,"best%d_%s_%s.bin",lvl,v[3],c>4?v[4]:"-1");FILE*o=fopen(p,"wb");fwrite(&is[0].b,sizeof(G),1,o);fclose(o);}
