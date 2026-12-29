#define main unused_pack_command
#include "fern_encoder.cpp"
#undef main
#include <mutex>

// A high-entropy Windows-generated key, never a human password.
extern "C" bool seal(const u8* key, const u8* src,size_t size,u8* dest) noexcept {
 try {
    static std::mutex guard;
    std::lock_guard<std::mutex> lock(guard);
    std::vector<u8> output;
    std::string err;
    if(!fern_pack({src,src+size},std::string((const char*)key,32),false,256,false,true,output,err)
        || output.size()!=size+93) return false;
    memcpy(dest,output.data(),output.size());
    return true;
 } catch(...) {return false;}
}
