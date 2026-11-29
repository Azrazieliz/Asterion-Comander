#include "native_vision.h"
#include "llama.h"
#include <fstream>
#include <iostream>
#include <iterator>
#include <cstdlib>
int main(int argc,char **argv){
    if((argc==6&&std::string(argv[3])=="--pcm16k")||
       ((argc==5||argc==6)&&std::string(argv[3])=="--transcribe-pcm16k")){
        bool transcribe=std::string(argv[3])=="--transcribe-pcm16k";
        std::ifstream audio(argv[4],std::ios::binary|std::ios::ate);
        auto length=audio.tellg();
        if(length<6400||length>60*16000*4||length%sizeof(float)!=0)return 2;
        std::vector<float> pcm(static_cast<size_t>(length)/sizeof(float));
        audio.seekg(0);
        if(!audio.read(reinterpret_cast<char*>(pcm.data()),length))return 2;
        llama_backend_init();
        VisionResult result;std::string error;
        bool ok=run_native_audio(argv[1],argv[2],pcm,argc==5?"":argv[5],transcribe,4096,192,4,
            [](){return false;},[](int n){std::cerr<<"prompt_tokens="<<n<<"\n";return true;},
            [](const char*,int){return true;},result,error);
        if(ok){std::cout<<result.text<<"\n";
            std::cerr<<"generated_tokens="<<result.generated_tokens<<" end_of_generation="<<result.end_of_generation<<"\n";
        }else std::cerr<<error<<"\n";
        llama_backend_free();return ok?0:1;
    }
    if(argc<7||argc>10)return 2;
    int w=std::atoi(argv[3]),h=std::atoi(argv[4]);
    if(w<1||h<1||w>1024||h>1024)return 2;
    std::vector<std::vector<uint8_t>> pixels(argc-6);
    std::vector<VisionFrame> frames;
    for(int i=5;i<argc-1;++i){
        std::ifstream in(argv[i],std::ios::binary);
        auto &rgb=pixels[i-5];
        rgb.resize(static_cast<size_t>(w)*h*3);
        if(!in.read(reinterpret_cast<char*>(rgb.data()),rgb.size())||in.peek()!=EOF)return 2;
        frames.push_back({w,h,rgb.data(),rgb.size()});
    }
    llama_backend_init();
    VisionResult result;std::string error;
    bool ok=run_native_vision(argv[1],argv[2],frames,argv[argc-1],2048,96,4,
        [](){return false;},[](int n){std::cerr<<"prompt_tokens="<<n<<"\n";return true;},
        [](const char*,int){return true;},result,error);
    if(ok){
        std::cout<<result.text<<"\n";
        std::cerr<<"generated_tokens="<<result.generated_tokens<<" end_of_generation="<<result.end_of_generation<<"\n";
    }else std::cerr<<error<<"\n";
    llama_backend_free();return ok?0:1;
}
