// A model of the A2 shape, of either size, sounds as NAM Core's generic calculation makes it,
// whatever computes it: the references of fixtures/a2 were made by that calculation.
namespace a2referencetest {
constexpr size_t Rate=48000;
// Two seconds of played guitar in the reference recording, and the chain's block.
constexpr size_t From=8*Rate,Length=2*Rate;
constexpr int Block=256;
// The energy of what differs against the sound's, in dB: the reference's 24 bits alone make -127, and
// a hundredth of a percent of noise on the model's weights, -74.
constexpr double MaximumGap=-90;
// The samples of a mono 24-bit PCM file at 48 kHz, `count` of them from the sample `from`.
std::vector<float> samples(const std::filesystem::path& path,size_t from,size_t count) {
    std::ifstream file(path,std::ios::binary);
    if(!file)throw std::runtime_error("recording missing: "+utf8(path));
    const std::vector<uint8_t> bytes((std::istreambuf_iterator<char>(file)),{});
    const auto u16=[&](size_t i) {return uint32_t(bytes.at(i))|uint32_t(bytes.at(i+1))<<8;};
    const auto u32=[&](size_t i) {return u16(i)|u16(i+2)<<16;};
    for(size_t at=12;at+8<=bytes.size();at+=8+u32(at+4)+(u32(at+4)&1)) {
        const std::string id(bytes.begin()+static_cast<std::ptrdiff_t>(at),bytes.begin()+static_cast<std::ptrdiff_t>(at)+4);
        if(id=="fmt ")check(u16(at+8)==1 && u16(at+10)==1 && u32(at+12)==Rate && u16(at+22)==24,"mono 24-bit PCM at 48 kHz");
        if(id!="data")continue;
        check(u32(at+4)>=3*(from+count),"a recording long enough");
        std::vector<float> out(count);
        for(size_t i=0;i<count;++i) {
            const size_t b=at+8+3*(from+i);
            out[i]=static_cast<float>(int32_t(uint32_t(bytes.at(b))<<8|uint32_t(bytes.at(b+1))<<16|uint32_t(bytes.at(b+2))<<24)>>8)/8388608.f;
        }
        return out;
    }
    throw std::runtime_error("no samples in: "+utf8(path));
}
std::filesystem::path scratch() {
    const auto folder=std::filesystem::temp_directory_path()/"namplivi-a2-tests";std::filesystem::create_directories(folder);return folder;
}
Json container(const Json& manifest) {
    std::ifstream source(fromUtf8(asset(manifest,"A2").at("path").get<std::string>()),std::ios::binary);return Json::parse(source);
}
Json written(const Json& model) {
    const auto path=scratch()/"model.nam";
    {std::ofstream file(path,std::ios::binary);file<<model.dump();}
    return normalizationtest::modelFile(path);
}
// Plays `model` on the guitar and compares it with the reference `name`; `engine`: whether the A2
// engine plays it.
void compare(const Json& model,const char* name,bool engine) {
    const auto guitar=samples(repository()/"engine/reference/guitar-di.wav",From,Length);
    const auto reference=samples(repository()/"fixtures/a2"/(std::string(name)+".wav"),0,Length);
    Handle e;ok(namplivi_offline(e.h,48000,Block));
    const auto built=namplivi_test_a2_models();
    load(e.h,Json::array({node(model)}),1);ok(namplivi_mute(e.h,0));
    check((namplivi_test_a2_models()>built)==engine,"the calculation that plays the model");
    const auto out=render(e.h,guitar);
    double error=0,energy=0,furthest=0;
    for(size_t i=0;i<Length;++i) {
        const double gap=double(out[i])-reference[i];
        error+=gap*gap;energy+=double(reference[i])*reference[i];furthest=std::max(furthest,std::abs(gap));
    }
    check(energy>0,"a reference with sound");
    const double distance=10*std::log10(error/energy);
    std::cout<<"A2 REFERENCE "<<name<<(engine ? "" : ", rate not declared")<<": "<<distance<<" dB against the sound, furthest sample "<<furthest<<"\n";
    check(distance<MaximumGap,"the sound of the generic calculation");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"no allocation, no fault");
}
void soundsAsTheGenericCalculation(const Json& manifest) {
    std::cout<<"TEST A2 models sound as NAM Core's generic calculation makes them\n";
    const auto sizes=container(manifest).at("config").at("submodels");
    const char* names[]{"a2-lite","a2-full"};
    for(int size=0;size<2;++size) {
        auto model=asset(manifest,"A2");model["submodel"]=size;
        compare(model,names[size],true);
        // Without a declared rate, NAM Core's own A2 calculation plays the model.
        auto undeclared=sizes.at(static_cast<size_t>(size)).at("model");undeclared.erase("sample_rate");
        auto consented=written(undeclared);consented["assumedSampleRate"]=48000;
        compare(consented,names[size],false);
    }
}
// The same models with weights so large that their sound overflows.
void aModelThatOverflowsIsRefused(const Json& manifest) {
    std::cout<<"TEST an A2 model whose output is not finite is refused when it loads\n";
    const auto whole=container(manifest);
    for(const auto& submodel:whole.at("config").at("submodels")) {
        auto model=submodel.at("model");model["sample_rate"]=48000;
        for(auto& weight:model["weights"])weight=weight.get<double>()*1e6;
        const auto built=namplivi_test_a2_models();
        Handle e;ok(namplivi_offline(e.h,48000,Block));ok(namplivi_cancel(e.h,1));
        check(submit(e.h,Json::array({node(written(model))}),1)==NAMPLIVI_ERROR,"a model that overflows is refused");
        check(lastError().find("its sound is faulty")!=std::string::npos,"the refusal names the output");
        check(namplivi_test_a2_models()>built,"the A2 engine computed it");
    }
}
}
void a2ReferenceTests(const Json& manifest) {
    a2referencetest::aModelThatOverflowsIsRefused(manifest);
    a2referencetest::soundsAsTheGenericCalculation(manifest);
    std::filesystem::remove_all(a2referencetest::scratch());
    std::cout<<"PASS A2 models against their reference\n";
}
