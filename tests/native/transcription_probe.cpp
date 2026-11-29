#include "native_transcription.h"
#include <fstream>
#include <iostream>
int main(int argc,char **argv){
    if(argc!=4)return 2;
    std::ifstream audio(argv[2],std::ios::binary|std::ios::ate);
    auto length=audio.tellg();
    if(length<6400||length>60*16000*4||length%sizeof(float)!=0)return 2;
    std::vector<float> samples(static_cast<size_t>(length)/sizeof(float));
    audio.seekg(0);
    if(!audio.read(reinterpret_cast<char*>(samples.data()),length))return 2;
    std::string text,error;
    if(!transcribe_pcm(argv[1],samples,argv[3],4,[](){return false;},text,error)){
        std::cerr<<error<<"\n";return 1;
    }
    std::cout<<text<<"\n";
}
