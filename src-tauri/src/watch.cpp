#define NOMINMAX
#include <windows.h>
#include <appmodel.h>
#include <commctrl.h>
#include <dwmapi.h>
#include <shlobj.h>
#include <wintrust.h>
#include <string>
#include <vector>
using namespace std;
extern "C" bool signed_file(const wchar_t* path);

// Reports new and renamed files until the callback returns false or the folder goes away.
using FileEvent=bool(*)(void*,DWORD,const wchar_t*,size_t);
extern "C" bool watch_folder(const wchar_t* path,void* ctx,FileEvent event){
 HANDLE dir=CreateFileW(path,FILE_LIST_DIRECTORY,FILE_SHARE_READ|FILE_SHARE_WRITE|FILE_SHARE_DELETE,nullptr,OPEN_EXISTING,FILE_FLAG_BACKUP_SEMANTICS,nullptr);
 if(dir==INVALID_HANDLE_VALUE)return false;
 vector<DWORD> buffer(16384);
 DWORD bytes=0;bool more=true;
 if(!event(ctx,0,L"",0)){CloseHandle(dir);return true;}
 while(more&&ReadDirectoryChangesW(dir,buffer.data(),DWORD(buffer.size()*sizeof(DWORD)),FALSE,FILE_NOTIFY_CHANGE_FILE_NAME,&bytes,nullptr,nullptr)){
 if(!bytes)continue;
 for(auto at=(BYTE*)buffer.data();more;){
 auto info=(FILE_NOTIFY_INFORMATION*)at;
 more=event(ctx,info->Action,info->FileName,info->FileNameLength/sizeof(wchar_t));
 if(!info->NextEntryOffset)break;
 at+=info->NextEntryOffset;
 }
 }
 CloseHandle(dir);return !more;
}
static HRESULT CALLBACK bringForward(HWND win,UINT msg,WPARAM,LPARAM,LONG_PTR){
 if(msg==TDN_CREATED){SetWindowPos(win,HWND_TOPMOST,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE);SetForegroundWindow(win);}
 return S_OK;
}
// 0 keeps the file, 1 deletes it, 2 shows it in its folder.
extern "C" int download_alert(const wchar_t* path,const wchar_t* name){
 wstring text=name;text+=L"\n\n";
 text+=signed_file(path)?L"\u2022 Windows verified the file's signature.\n":L"\u2022 No verified publisher found by the local signature check.\n";
 text+=L"\u2022 This file type can run code or contain programs.\n\nOnly open files you trust. A signature does not establish safety.";
 TASKDIALOG_BUTTON actions[]={{101,L"Keep"},{102,L"Delete"},{103,L"Show in folder"}};
 TASKDIALOGCONFIG t{sizeof t};t.pszWindowTitle=L"Square \u00B7 Download Guard";t.pszMainIcon=TD_WARNING_ICON;
 t.dwFlags=TDF_ALLOW_DIALOG_CANCELLATION|TDF_SIZE_TO_CONTENT;t.pfCallback=bringForward;
 t.pszMainInstruction=L"Do you trust this download?";t.pszContent=text.c_str();
 t.pszFooter=L"Turn this off in Square \u2192 Settings \u2192 General.";t.pszFooterIcon=TD_INFORMATION_ICON;
 t.pButtons=actions;t.cButtons=3;t.nDefaultButton=101;
 int choice=0;if(FAILED(TaskDialogIndirect(&t,&choice,nullptr,nullptr)))return 0;
 return choice==102?1:choice==103?2:0;
}
extern "C" bool show_in_folder(const wchar_t* path){
 auto co=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
 bool ok=false;
 if(auto id=ILCreateFromPathW(path)){ok=SUCCEEDED(SHOpenFolderAndSelectItems(id,0,nullptr,0));ILFree(id);}
 if(SUCCEEDED(co))CoUninitialize();
 return ok;
}
extern "C" bool shortcut_target(const wchar_t* path,wchar_t* out,int size){
 auto co=CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
 IShellLinkW* link=nullptr;IPersistFile* file=nullptr;bool ok=false;
 if(SUCCEEDED(CoCreateInstance(CLSID_ShellLink,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&link)))&&
 SUCCEEDED(link->QueryInterface(IID_PPV_ARGS(&file)))&&SUCCEEDED(file->Load(path,STGM_READ)))
 ok=link->GetPath(out,size,nullptr,0)==S_OK&&*out;
 if(file)file->Release();if(link)link->Release();
 if(SUCCEEDED(co))CoUninitialize();
 return ok;
}
using App=void(*)(void*,ULONGLONG,const wchar_t*,const wchar_t*,const wchar_t*);
struct Running{void* ctx;App row;vector<DWORD> seen;};
static BOOL CALLBACK eachWindow(HWND h,LPARAM data){
 auto& run=*(Running*)data;
 if(!IsWindowVisible(h)||GetWindow(h,GW_OWNER)||(GetWindowLongPtrW(h,GWL_EXSTYLE)&WS_EX_TOOLWINDOW))return TRUE;
 wchar_t title[256]{},kind[64]{};
 if(!GetWindowTextW(h,title,256))return TRUE;
 RECT r;if(!IsIconic(h)&&(!GetWindowRect(h,&r)||r.right-r.left<320||r.bottom-r.top<200))return TRUE;
 GetClassNameW(h,kind,64);
 DWORD pid=0;
 if(!wcscmp(kind,L"ApplicationFrameWindow")){
 // Store apps draw inside a host window. Suspended ones stay cloaked.
 DWORD cloaked=0;DwmGetWindowAttribute(h,DWMWA_CLOAKED,&cloaked,sizeof cloaked);
 HWND core=FindWindowExW(h,nullptr,L"Windows.UI.Core.CoreWindow",nullptr);
 if(cloaked||!core)return TRUE;
 GetWindowThreadProcessId(core,&pid);
 }else GetWindowThreadProcessId(h,&pid);
 if(!pid||pid==GetCurrentProcessId())return TRUE;
 for(auto p:run.seen)if(p==pid)return TRUE;
 HANDLE proc=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);if(!proc)return TRUE;
 wchar_t path[4096]{},model[256]{};DWORD n=4096;UINT32 length=256;FILETIME born,e,k,u;
 if(QueryFullProcessImageNameW(proc,0,path,&n)&&GetProcessTimes(proc,&born,&e,&k,&u)){
 if(GetApplicationUserModelId(proc,&length,model)!=ERROR_SUCCESS)*model=0;
 run.seen.push_back(pid);
 auto time=((ULONGLONG)born.dwHighDateTime<<32)+born.dwLowDateTime;
 run.row(run.ctx,(time-116444736000000000ULL)/10000,path,model,title);
 }
 CloseHandle(proc);return TRUE;
}
extern "C" void running_apps(void* ctx,App row){
 Running run{ctx,row,{}};EnumWindows(eachWindow,(LPARAM)&run);
}
