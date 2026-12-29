#define main unused_unpack_command
#include "fern_decoder.cpp"
#undef main
extern "C" bool unseal(const u8* key,const u8* src,size_t size,u8* dest) noexcept {
 try {
    FernHeader h;
    std::string err;
    std::vector<u8> output;
    if (!fern_parse_header(src,size,h) || h.kdf!=1 || h.flags!=2 || h.cipher!=1 || h.iters!=256 ||
        h.plainSize!=size-93 || h.bodySize!=size-93) return false;
    if(!fern_unpack({src,src+size},std::string((const char*)key,32),output,h,err)
        || output.size()!=size-93) return false;
    if(output.size()) memcpy(dest,output.data(),output.size());
    return true;
 } catch(...) {return false;}
}
