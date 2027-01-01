/* Saint-Venant torsion on a grid: div(c grad phi) = -2, phi = 0 outside, c huge in a hole. A quarter by symmetry is not used: plain and slow. */
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>
int nx,ny; double h,W,H,t,tw,tf; int kind;
static int mat(double y,double z){ y=fabs(y);z=fabs(z); if(y>W/2||z>H/2) return 0; if(kind==0) return 1; if(kind==1) return (y>W/2-t||z>H/2-t)?1:2; return (z>H/2-tf||y<tw/2)?1:0; }
int main(int a,char**v){ kind=atoi(v[1]);W=atof(v[2]);H=atof(v[3]);t=atof(v[4]);tw=t;tf=a>6?atof(v[6]):t; h=atof(v[5]); nx=(int)round(W/h);ny=(int)round(H/h); /* nodes at cell corners, cells carry c */
 int N=(nx+1)*(ny+1); double*p=calloc(N,8),*r=calloc(N,8),*d=calloc(N,8),*q=calloc(N,8),*D=calloc(N,8),*b=calloc(N,8); int*c=calloc(nx*ny,4); char*fix=malloc(N); memset(fix,1,N);
 for(int j=0;j<ny;j++)for(int i=0;i<nx;i++) c[j*nx+i]=mat(-W/2+(i+.5)*h,-H/2+(j+.5)*h);
 #define C(i,j) ((i)<0||(j)<0||(i)>=nx||(j)>=ny?0:c[(j)*nx+(i)])
 #define K(x) ((x)==2?1e5:(x)==1?1.:0.)
 for(int j=0;j<=ny;j++)for(int i=0;i<=nx;i++){int s=C(i,j)&&C(i-1,j)&&C(i,j-1)&&C(i-1,j-1); int k=j*(nx+1)+i; fix[k]=!s; if(s){ b[k]=2*h*h; }}
 /* bilinear elements */
 #define APPLY(x,y) { memset(y,0,N*8); for(int j=0;j<ny;j++)for(int i=0;i<nx;i++){int m=c[j*nx+i]; if(!m) continue; double k=K(m)/6; int n0=j*(nx+1)+i,n1=n0+1,n2=n1+nx+1,n3=n0+nx+1; double x0=x[n0],x1=x[n1],x2=x[n2],x3=x[n3]; y[n0]+=k*(4*x0-x1-2*x2-x3); y[n1]+=k*(4*x1-x0-2*x3-x2); y[n2]+=k*(4*x2-x1-2*x0-x3); y[n3]+=k*(4*x3-x0-2*x1-x2);} for(int k=0;k<N;k++) if(fix[k]) y[k]=0; }
 for(int j=0;j<ny;j++)for(int i=0;i<nx;i++){int m=c[j*nx+i]; double k=K(m)*4/6; int n0=j*(nx+1)+i; D[n0]+=k;D[n0+1]+=k;D[n0+nx+1]+=k;D[n0+nx+2]+=k;}
 double rz=0; for(int k=0;k<N;k++){ r[k]=b[k]; d[k]=fix[k]?0:r[k]/D[k]; rz+=r[k]*d[k]; } double r0=rz;
 int it; for(it=0;it<200000&&rz>1e-20*r0;it++){ APPLY(d,q); double dq=0; for(int k=0;k<N;k++) dq+=d[k]*q[k]; double al=rz/dq,z=0; for(int k=0;k<N;k++) if(!fix[k]){ p[k]+=al*d[k]; r[k]-=al*q[k]; z+=r[k]*r[k]/D[k]; } double be=z/rz; rz=z; for(int k=0;k<N;k++) if(!fix[k]) d[k]=r[k]/D[k]+be*d[k]; }
 double J=0; for(int k=0;k<N;k++) J+=2*p[k]*h*h; /* T = 2 int phi, with the hole's constant */
 int mi=nx/2,mj=ny/2; 
 /* slope at the surface by a parabola through the three nearest nodes */
 #define P(i,j) p[(j)*(nx+1)+(i)]
 printf("J %.6g (%d steps)",J,it);
 double e=(4*P(1,mj)-P(2,mj))/(2*h); printf("  outer face, middle of the height side: tau J/T... tau/T %.6g",e/J);
 double f=(4*P(mi,1)-P(mi,2))/(2*h); printf("  middle of the width side: %.6g",f/J);
 if(kind==1){int n=(int)round(t/h); double g=(3*P(n,mj)-4*P(n-1,mj)+P(n-2,mj))/(2*h); printf("  inner face, height side %.6g",g/J);}
 if(kind==2){ double g=(4*P((int)round((W-tw)/2/h)+1,mj)-P((int)round((W-tw)/2/h)+2,mj))/(2*h); printf("  web face %.6g",g/J); double m=0; for(int i=2;i<nx-1;i++){double s=(4*P(i,1)-P(i,2))/(2*h); if(s>m)m=s;} printf("  largest on the flange's outside %.6g",m/J);} 
 printf("\n"); }
