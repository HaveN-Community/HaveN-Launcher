// clang -target x86_64-pc-windows-msvc -O2 -ffreestanding -fno-stack-protector -mno-stack-arg-probe -fno-builtin -c memory.c -o memory.obj; a kernel32.def with the names below -> rust-lld -flavor link /lib /def:kernel32.def /machine:x64 /out:kernel32.lib; rust-lld -flavor link /subsystem:console /entry:start /nodefaultlib memory.obj kernel32.lib /out:memory.exe
typedef void *H; typedef unsigned int U; typedef long long Q; typedef unsigned long long Z;
#define I __declspec(dllimport)
I H __stdcall GetProcessHeap(void); I void* __stdcall HeapAlloc(H,U,Z); I int __stdcall HeapFree(H,U,void*); I int __stdcall HeapValidate(H,U,void*); I H __stdcall HeapCreate(U,Z,Z);
I H __stdcall GetStdHandle(U); I int __stdcall WriteFile(H,const void*,U,U*,void*); I void __stdcall ExitProcess(U);
I int __stdcall QueryPerformanceCounter(Q*); I int __stdcall QueryPerformanceFrequency(Q*); I H __stdcall CreateThread(void*,Z,void*,void*,U,U*); I U __stdcall WaitForMultipleObjects(U,H*,int,U);
#define N 20000
static void *kept[4][N]; static H heap; static volatile int bad; static int size=32;
static Q f; static int us(Q a){ Q q; QueryPerformanceCounter(&q); return (int)((q-a)*1000/f); }
static void say(const char*w,int v){ char b[90]; int i=0; while(*w) b[i++]=*w++; char d[16]; int k=0; do{ d[k++]='0'+v%10; v/=10; }while(v); while(k) b[i++]=d[--k]; b[i++]='\r'; b[i++]='\n'; U did; WriteFile(GetStdHandle((U)-11),b,i,&did,0); }
static U __stdcall work(void*p){ Z t=(Z)p; for(int r=0;r<40;r++){ for(int i=0;i<N;i++){ Z*x=HeapAlloc(heap,8,size); if(!x||x[0]||x[2]) bad++; x[0]=i*7+t; x[2]=(Z)x; kept[t][i]=x; } for(int i=0;i<N;i++){ Z*x=kept[t][i]; if(x[0]!=i*7+t||x[2]!=(Z)x) bad++; HeapFree(heap,0,x); } } return 0; }
static void round_(const char*w,int threads){ Q a; QueryPerformanceCounter(&a); H h[4]; for(Z t=0;t<threads;t++) h[t]=CreateThread(0,0,work,(void*)t,0,0); WaitForMultipleObjects(threads,h,1,(U)-1); say(w,us(a)); }
static void *many[60000];
static void scatter(void){ unsigned s=7; for(int i=0;i<60000;i++){ s=s*1103515245+12345; many[i]=HeapAlloc(heap,0,33000+((s>>16)%4000)*8); } for(int i=0;i<60000;i+=2) HeapFree(heap,0,many[i]); }
static void small(void){ unsigned s=9; for(int i=0;i<60000;i++){ s=s*1103515245+12345; many[i]=HeapAlloc(heap,0,600+((s>>16)%110)*8); } for(int i=0;i<60000;i+=2) HeapFree(heap,0,many[i]); }
void start(void){ QueryPerformanceFrequency(&f); heap=GetProcessHeap(); work(0); 
  round_("32 bytes, 1 thread, ms: ",1); round_("32 bytes, 4 threads, ms: ",4); round_("32 bytes, 1 thread, ms: ",1); round_("32 bytes, 4 threads, ms: ",4);
  size=96; round_("96 bytes, 1 thread, ms: ",1); size=32; Q a; say("whole: ",HeapValidate(heap,0,0));
  small(); round_("scattered, 1 thread, ms: ",1); round_("scattered, 4 threads, ms: ",4); round_("scattered, 4 threads, ms: ",4); say("whole: ",HeapValidate(heap,0,0));
  heap=HeapCreate(0,0,0); round_("another heap, 1 thread, ms: ",1); say("whole: ",HeapValidate(heap,0,0)); say("wrong contents: ",bad); ExitProcess(0); }
