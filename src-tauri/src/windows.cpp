#define NOMINMAX
#include <windows.h>
#include <bcrypt.h>
#include <wincrypt.h>
#include <shlobj.h>
#include <shellapi.h>
#include <commctrl.h>
#include <vector>
#include <string>

extern "C" int profile_key(BYTE* key,BYTE* blob,int len) {
 DATA_BLOB input{},output{};
 if(!len) {
   if(BCryptGenRandom(NULL,key,32,BCRYPT_USE_SYSTEM_PREFERRED_RNG)!=0) return 0;
   input={32,key};
   if(!CryptProtectData(&input,L"Square",nullptr,nullptr,nullptr,CRYPTPROTECT_UI_FORBIDDEN,&output))return 0;
 } else {
   input={(DWORD)len,blob};
   if(!CryptUnprotectData(&input,nullptr,nullptr,nullptr,nullptr,CRYPTPROTECT_UI_FORBIDDEN,&output))return 0;
 }
 int result=0;
 if(len && output.cbData==32){memcpy(key,output.pbData,32);result=32;}
 if(!len && output.cbData<=4096){memcpy(blob,output.pbData,output.cbData);result=output.cbData;}
 SecureZeroMemory(output.pbData,output.cbData);
 LocalFree(output.pbData);
 return result;
}
extern "C" bool launch(const wchar_t* target,const wchar_t* cwd) {
 auto co=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
 SHELLEXECUTEINFOW info{sizeof(info)};
 info.fMask=SEE_MASK_NOASYNC|SEE_MASK_FLAG_NO_UI;
 info.lpFile=target;
 info.lpDirectory=cwd;
 info.nShow=SW_SHOWNORMAL;
 bool ok=ShellExecuteExW(&info);
 if(SUCCEEDED(co))CoUninitialize();
 return ok;
}
extern "C" int icon_pixels(const wchar_t* path,BYTE* pixels) {
 auto co=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
 IShellItemImageFactory* item=nullptr;
 int n=0;
 if(SUCCEEDED(SHCreateItemFromParsingName(path,nullptr,IID_PPV_ARGS(&item)))){
  HBITMAP bmp=nullptr;
  if(SUCCEEDED(item->GetImage({256,256},SIIGBF_ICONONLY,&bmp))){
    BITMAP bm{};
    GetObject(bmp,sizeof(bm),&bm);
    if(bm.bmWidth==bm.bmHeight && bm.bmWidth>0 && bm.bmWidth<=256){
      BITMAPINFO bi{};
      bi.bmiHeader={sizeof(BITMAPINFOHEADER),bm.bmWidth,-bm.bmHeight,1,32,BI_RGB};
      HDC dc=GetDC(nullptr);
      if(GetDIBits(dc,bmp,0,bm.bmHeight,pixels,&bi,DIB_RGB_COLORS))n=bm.bmWidth;
      ReleaseDC(nullptr,dc);
    }
    DeleteObject(bmp);
  }
  item->Release();
 }
 if(SUCCEEDED(co)) CoUninitialize();
 return n;
}
using Notify=void(*)();
LRESULT CALLBACK changes(HWND h,UINT m,WPARAM w,LPARAM l,UINT_PTR id,DWORD_PTR callback){
 if(m==WM_CLIPBOARDUPDATE && GetClipboardOwner()!=h) reinterpret_cast<Notify>(callback)();
 if(m==WM_NCDESTROY){RemoveClipboardFormatListener(h);RemoveWindowSubclass(h,changes,id);}
 return DefSubclassProc(h,m,w,l);
}
extern "C" bool subscribe(HWND h,Notify callback){
 return SetWindowSubclass(h,changes,4721,(DWORD_PTR)callback) && AddClipboardFormatListener(h);
}
struct ClipLock {
 bool ok=false;
 ClipLock(HWND h){
   for(int i=0;i<10 && !(ok=OpenClipboard(h));++i) Sleep(12);
 }
 ~ClipLock(){if(ok)CloseClipboard();}
};
static bool blocked(){
 if(IsClipboardFormatAvailable(RegisterClipboardFormatW(L"ExcludeClipboardContentFromMonitorProcessing")))return true;
 UINT fmt=RegisterClipboardFormatW(L"CanIncludeInClipboardHistory");
 if(!IsClipboardFormatAvailable(fmt)) return false;
 auto mem=GetClipboardData(fmt);
 auto p=(DWORD*)GlobalLock(mem);
 bool exclude=!p || GlobalSize(mem)<4 || !*p;
 if(p)GlobalUnlock(mem);
 return exclude;
}
using Receiver = void(*)(int,const BYTE*,size_t,void*);
static int read_data(int i, HANDLE data, Receiver receive, void* ctx) {
   if(i==0){
     auto drop=(HDROP)data;
     UINT count=DragQueryFileW(drop,0xffffffff,NULL,0);
     if(!count || count>4096)return -1;
     std::vector<wchar_t> paths;
     for(UINT j=0;j<count;j++){
       UINT len=DragQueryFileW(drop,j,NULL,0);
       if(!len || paths.size()+len>1024*1024)return -1;
       auto start=paths.size(); paths.resize(start+len+1);
       DragQueryFileW(drop,j,paths.data()+start,len+1);
     }
     paths.push_back(0);
     receive(i,(BYTE*)paths.data(),paths.size()*2,ctx);
     return 1;
   }
   size_t n=GlobalSize(data);
   if(n>48*1024*1024)return -1;
   auto p=(BYTE*)GlobalLock(data);
   if(p){
     if(i==3)n=wcsnlen((wchar_t*)p,n/2)*2;
     if(n)receive(i,p,n,ctx);
     GlobalUnlock(data);
     return 1;
   }
 return 0;
}
extern "C" int capture(HWND h, Receiver receive,void* ctx) noexcept {
 try {
   ClipLock lock(h);
   if(!lock.ok || GetClipboardOwner()==h || blocked())return 0;
   UINT formats[]={CF_HDROP,RegisterClipboardFormatW(L"PNG"),CF_DIB,CF_UNICODETEXT};
   for(int i=0;i<4;i++){
     if(!IsClipboardFormatAvailable(formats[i]))continue;
     HANDLE data=GetClipboardData(formats[i]);
     if(!data)continue;
     int result=read_data(i,data,receive,ctx);
     if(result)return result;
   }
   return 0;
 } catch (...) { return -1; }
}
static HGLOBAL make_data(int kind,const BYTE* src,size_t n) {
 if(kind<0 || kind>3)return nullptr;
 size_t head=kind==0?sizeof(DROPFILES):0;
 HGLOBAL mem=GlobalAlloc(GMEM_MOVEABLE|GMEM_ZEROINIT,n+head+(kind==3?2:0));
 if(!mem)return nullptr;
 auto p=(BYTE*)GlobalLock(mem);
 if(!p){GlobalFree(mem);return nullptr;}
 if(!kind){auto d=(DROPFILES*)p;d->pFiles=(DWORD)head;d->fWide=TRUE;}
 memcpy(p+head,src,n);
 GlobalUnlock(mem);
 return mem;
}
extern "C" int test_transfer(int kind, const BYTE* src, size_t n, Receiver receive, void* ctx){
 auto mem=make_data(kind,src,n);
 if(!mem)return 0;
 int status=read_data(kind,mem,receive,ctx);
 GlobalFree(mem);
 return status;
}
extern "C" bool restore(HWND h,int kind,const BYTE* src,size_t n) {
 UINT formats[]={CF_HDROP,RegisterClipboardFormatW(L"PNG"),CF_DIB,CF_UNICODETEXT};
 auto mem=make_data(kind,src,n);
 if(!mem)return false;
 ClipLock lock(h);
 if(lock.ok && EmptyClipboard() && SetClipboardData(formats[kind],mem))return true;
 GlobalFree(mem);return false;
}
#include <commdlg.h>
extern "C" bool pick_shortcut(const wchar_t* start, wchar_t* result){
 OPENFILENAMEW dialog{};
 dialog.lStructSize=sizeof(dialog);
 dialog.lpstrFile=result;
 dialog.nMaxFile=32768;
 dialog.lpstrInitialDir=start;
 dialog.lpstrTitle=L"Add game shortcut";
 dialog.lpstrFilter=L"Game shortcuts (*.lnk, *.url)\0*.lnk;*.url\0\0";
 dialog.Flags=OFN_EXPLORER|OFN_NOCHANGEDIR|OFN_NODEREFERENCELINKS|OFN_FILEMUSTEXIST;
 return GetOpenFileNameW(&dialog)!=FALSE;
}
