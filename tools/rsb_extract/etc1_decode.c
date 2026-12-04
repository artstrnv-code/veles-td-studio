#include <stdint.h>
#include <stddef.h>
static const int modifiers[8][2]={{2,8},{5,17},{9,29},{13,42},{18,60},{24,80},{33,106},{47,183}};
static int clamp(int x){return x<0?0:x>255?255:x;}
static int extend4(int x){return (x<<4)|x;}
static int extend5(int x){return (x<<3)|(x>>2);}
static int sign3(int x){return x>=4?x-8:x;}
void decode_etc1_a8(const unsigned char *src, int width, int height, unsigned char *dst){
  int bxcount=width/4,bycount=height/4;
  // ETC1 RGB 4 bits/px, followed by a full-resolution A8 plane.
  size_t color_len=(size_t)width*height/2;
  const unsigned char *alpha=src+color_len;
  for(int by=0;by<bycount;by++)for(int bx=0;bx<bxcount;bx++){
    const unsigned char *s=src+((size_t)by*bxcount+bx)*8;
    uint64_t block=0;
    for(int k=0;k<8;k++)block=(block<<8)|s[k];
    uint32_t hi=(uint32_t)(block>>32),lo=(uint32_t)block;
    int diff=(hi>>1)&1,flip=hi&1;
    int r[2],g[2],b[2];
    if(diff){
      int rr=(hi>>27)&31,gg=(hi>>19)&31,bb=(hi>>11)&31;
      r[0]=extend5(rr);g[0]=extend5(gg);b[0]=extend5(bb);
      r[1]=extend5((rr+sign3((hi>>24)&7))&31);
      g[1]=extend5((gg+sign3((hi>>16)&7))&31);
      b[1]=extend5((bb+sign3((hi>>8)&7))&31);
    } else {
      r[0]=extend4((hi>>28)&15);r[1]=extend4((hi>>24)&15);
      g[0]=extend4((hi>>20)&15);g[1]=extend4((hi>>16)&15);
      b[0]=extend4((hi>>12)&15);b[1]=extend4((hi>>8)&15);
    }
    int tab[2]={(hi>>5)&7,(hi>>2)&7};
    for(int y=0;y<4;y++)for(int x=0;x<4;x++){
      int sub=flip?(y>=2):(x>=2);
      int pos=x*4+y;
      int idx=((lo>>(pos+16))&1)*2+((lo>>pos)&1);
      int mod=idx==0?modifiers[tab[sub]][0]:idx==1?modifiers[tab[sub]][1]:idx==2?-modifiers[tab[sub]][0]:-modifiers[tab[sub]][1];
      int px=bx*4+x,py=by*4+y;
      size_t pixel=(size_t)py*width+px;
      dst[pixel*4]=clamp(r[sub]+mod);
      dst[pixel*4+1]=clamp(g[sub]+mod);
      dst[pixel*4+2]=clamp(b[sub]+mod);
      dst[pixel*4+3]=alpha[pixel];
    }
  }
}
