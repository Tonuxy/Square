!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Microsoft\Edge\NativeMessagingHosts\app.square.guard"
  DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\app.square.guard"
  DeleteRegKey HKCU "Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\app.square.guard"
!macroend
