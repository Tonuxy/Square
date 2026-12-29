#define NOMINMAX
#include <windows.h>
#include <wintrust.h>
#include <softpub.h>
#include <commctrl.h>
#include <string>
#include <algorithm>
#include <mutex>
using namespace std;
extern "C" bool set_background(const wchar_t* path){
 return SystemParametersInfoW(SPI_SETDESKWALLPAPER,0,(void*)path,SPIF_UPDATEINIFILE|SPIF_SENDCHANGE);
}
extern "C" void drives(void* ctx,void(*row)(void*,int,double,double)){
 DWORD mask=GetLogicalDrives();
 for(int i=0;i<26;i++)if(mask&(1<<i)){
 wchar_t root[]={wchar_t(L'A'+i),L':',L'\\',0};
 ULARGE_INTEGER available{},size{};
 if(GetDriveTypeW(root)==DRIVE_FIXED&&GetDiskFreeSpaceExW(root,&available,&size,nullptr)&&size.QuadPart)
 row(ctx,i,double(available.QuadPart),double(size.QuadPart));
 }
}
extern "C" void modes(void* ctx,void(*row)(void*,DWORD,DWORD,DWORD,bool)){
 DEVMODEW d{},cur{};cur.dmSize=d.dmSize=sizeof d;
 if(!EnumDisplaySettingsW(nullptr,ENUM_CURRENT_SETTINGS,&cur))return;
 for(int i=0;EnumDisplaySettingsW(nullptr,i,&d);i++){
 if(d.dmBitsPerPel!=cur.dmBitsPerPel||d.dmDisplayOrientation!=cur.dmDisplayOrientation||d.dmPelsWidth<820||d.dmPelsHeight<550||d.dmDisplayFrequency<2)continue;
 row(ctx,d.dmPelsWidth,d.dmPelsHeight,d.dmDisplayFrequency,d.dmPelsWidth==cur.dmPelsWidth&&d.dmPelsHeight==cur.dmPelsHeight&&d.dmDisplayFrequency==cur.dmDisplayFrequency);
 }
}
static HRESULT CALLBACK timeout(HWND win,UINT msg,WPARAM ms,LPARAM,LONG_PTR){
 if(msg==TDN_TIMER&&ms>15000)SendMessageW(win,TDM_CLICK_BUTTON,IDCANCEL,0);return S_OK;
}
extern "C" bool change_mode(DWORD x,DWORD y,DWORD hz){
 static mutex lock;unique_lock<mutex> guard(lock,try_to_lock);if(!guard)return false;
 DEVMODEW d{},old{};old.dmSize=d.dmSize=sizeof d;
 if(!EnumDisplaySettingsW(nullptr,ENUM_CURRENT_SETTINGS,&old))return false;
 for(int i=0;EnumDisplaySettingsW(nullptr,i,&d);i++){
 if(d.dmPelsWidth!=x||d.dmPelsHeight!=y||x<820||y<550||hz<2||d.dmDisplayFrequency!=hz||d.dmBitsPerPel!=old.dmBitsPerPel||d.dmDisplayOrientation!=old.dmDisplayOrientation)continue;
 if(ChangeDisplaySettingsW(&d,CDS_TEST)!=DISP_CHANGE_SUCCESSFUL||ChangeDisplaySettingsW(&d,0)!=DISP_CHANGE_SUCCESSFUL)return false;
 TASKDIALOG_BUTTON buttons[]={{101,L"Keep changes"},{IDCANCEL,L"Revert"}};
 TASKDIALOGCONFIG t{sizeof t};t.dwFlags=TDF_CALLBACK_TIMER|TDF_ALLOW_DIALOG_CANCELLATION;t.pfCallback=timeout;t.pszWindowTitle=L"Square";t.pszMainInstruction=L"Keep this display mode?";t.pszContent=L"Windows will revert in 15 seconds.";t.nDefaultButton=IDCANCEL;t.pButtons=buttons;t.cButtons=2;
 int choice=0;
 if(SUCCEEDED(TaskDialogIndirect(&t,&choice,nullptr,nullptr))&&choice==101&&ChangeDisplaySettingsW(&d,CDS_UPDATEREGISTRY)==DISP_CHANGE_SUCCESSFUL)return true;
 ChangeDisplaySettingsW(&old,0);return false;
 }
 return false;
}
static bool verified(const wchar_t* path){
 WINTRUST_FILE_INFO file{sizeof file};file.pcwszFilePath=path;
 WINTRUST_DATA data{sizeof data};data.dwUIChoice=WTD_UI_NONE;data.dwUnionChoice=WTD_CHOICE_FILE;data.pFile=&file;
 data.dwStateAction=WTD_STATEACTION_VERIFY;data.dwProvFlags=WTD_CACHE_ONLY_URL_RETRIEVAL;
 GUID action=WINTRUST_ACTION_GENERIC_VERIFY_V2;
 LONG status=WinVerifyTrust(nullptr,&action,&data);
 data.dwStateAction=WTD_STATEACTION_CLOSE;WinVerifyTrust(nullptr,&action,&data);
 return status==ERROR_SUCCESS;
}
extern "C" bool signed_file(const wchar_t* path){return verified(path);}
// Windows keeps the final say through ShellExecute, including its own security checks.
extern "C" int file_warning(const wchar_t* path,bool downloaded,bool shortcut,bool canDelete){
 if(!downloaded&&shortcut)return 1;
 bool signedFile=!shortcut&&verified(path);
 if(signedFile&&!downloaded)return 1;
 wstring message=path;message+=L"\n\n";
 if(downloaded)message+=L"\u2022 File is in Downloads or marked as downloaded from the Internet.\n";
 if(shortcut)message+=L"\u2022 Shortcut destination is not verified.\n";
 else if(!signedFile)message+=L"\u2022 No verified publisher found by the local signature check.\n";
 message+=L"\u2022 Online reputation and download counts are unavailable.\n\nOnly run files you trust. A signature does not establish safety.";
 TASKDIALOG_BUTTON actions[]={{IDCANCEL,L"Cancel"},{101,L"Run Anyway"},{102,L"Delete"}};
 TASKDIALOGCONFIG t{sizeof t};t.pszWindowTitle=L"Square \u00B7 File check";t.pszMainIcon=TD_WARNING_ICON;
 t.dwFlags=TDF_ALLOW_DIALOG_CANCELLATION|TDF_SIZE_TO_CONTENT;
 t.pszMainInstruction=L"This file has characteristics that require attention";t.pszContent=message.c_str();
 t.pButtons=actions;t.cButtons=canDelete?3:2;t.nDefaultButton=IDCANCEL;
 int choice=0;if(FAILED(TaskDialogIndirect(&t,&choice,nullptr,nullptr)))return 0;
 return choice==101?1:choice==102?2:0;
}

#include <vector>
extern "C" int primary_hdr(int desired){
 UINT32 paths=0,count=0;
 if(GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS,&paths,&count)!=ERROR_SUCCESS)return -1;
 vector<DISPLAYCONFIG_PATH_INFO> p(paths);
 vector<DISPLAYCONFIG_MODE_INFO> m(count);
 if(QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS,&paths,p.data(),&count,m.data(),nullptr)!=ERROR_SUCCESS)return -1;
 for(UINT32 i=0;i<paths;i++){
 auto index=p[i].sourceInfo.modeInfoIdx;
 if(index>=count||m[index].infoType!=DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE)continue;
 auto pos=m[index].sourceMode.position;
 if(pos.x||pos.y)continue;
 auto &t=p[i].targetInfo;
 DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2 info{};
 info.header={DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO_2,sizeof info,t.adapterId,t.id};
 if(DisplayConfigGetDeviceInfo(&info.header)!=ERROR_SUCCESS||!info.highDynamicRangeSupported||info.advancedColorLimitedByPolicy)return -1;
 if(desired<0)return info.highDynamicRangeUserEnabled;
 DISPLAYCONFIG_SET_HDR_STATE hdr{};
 hdr.header={DISPLAYCONFIG_DEVICE_INFO_SET_HDR_STATE,sizeof hdr,t.adapterId,t.id};
 hdr.enableHdr=desired==1;
 return DisplayConfigSetDeviceInfo(&hdr.header)==ERROR_SUCCESS?desired:-1;
 }
 return -1;
}

