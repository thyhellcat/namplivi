// Normalized corrects each model by its loudness on the reference recording, measured by the engine:
// models of very different gain come out close on other guitars, each still reacting to the
// guitar's level as it does, whatever loudness the file declares.
#include "loudness.h"
namespace normalizationtest {
int measure(const Json& asset,NampliviModelLoudness& out) {
    const auto text=asset.dump();return namplivi_measure_model(text.data(),static_cast<uint32_t>(text.size()),&out,sizeof(out));
}
NampliviModelLoudness measured(const Json& asset) {NampliviModelLoudness out{};ok(measure(asset,out));return out;}
Json modelFile(const std::filesystem::path& path) {
    std::ifstream source(path,std::ios::binary);
    if(!source)throw std::runtime_error("model missing: "+utf8(path));
    const std::vector<uint8_t> bytes((std::istreambuf_iterator<char>(source)),{});
    return Json{{"path",utf8(path)},{"sha256",irtest::sha256(bytes)}};
}
// Guitar amplifiers from very clean to saturated, and their loudness on the reference recording,
// in dB, as measured apart from the engine's own measurement, at the output of a Raw chain.
struct Amplifier {const char* name;std::filesystem::path path;double loudness;};
const std::vector<Amplifier>& amplifiers() {
    static const auto folder=repository()/"fixtures/amps";
    static const std::vector<Amplifier> all{{"RiffSmith Clean",folder/"riffsmith-clean.nam",-34.34},
        {"RiffSmith Distorted",folder/"riffsmith-distorted.nam",-14.40},{"Marshall JCM800 Clean",folder/"jcm800-clean.nam",-16.52},
        {"Fender Deluxe Reverb",std::filesystem::path(NAMPLIVI_CORE_MODELS)/"A2.nam",-23.06}};
    return all;
}

void kWeightingIsTheStandards() {
    std::cout<<"TEST the K-weighting is BS.1770's, and a full-scale 997 Hz sine measures -3.01\n";
    const namplivi::KWeighting k(48000);
    const std::array<double,5> shelf{1.53512485958697,-2.69169618940638,1.19839281085285,-1.69065929318241,0.73248077421585};
    const std::array<double,5> highPass{1.0,-2.0,1.0,-1.99004745483398,0.99007225036621};
    for(size_t i=0;i<5;++i) {
        check(std::abs(k.shelfCoefficients()[i]-shelf[i])<1e-8,"the shelf is the standard's at 48 kHz");
        check(std::abs(k.highPassCoefficients()[i]-highPass[i])<1e-8,"the high-pass is the standard's at 48 kHz");
    }
    for(double rate:{44100.0,48000.0}) {
        std::vector<double> sine(static_cast<size_t>(rate*10));
        for(size_t i=0;i<sine.size();++i)sine[i]=std::sin(2*std::numbers::pi*997*double(i)/rate);
        const double loudness=namplivi::kWeightedLoudness(std::span<const double>(sine),rate);
        std::cout<<"SINE at "<<rate<<" Hz: "<<loudness<<"\n";
        check(std::abs(loudness+3.01)<.02,"a full-scale 997 Hz sine measures -3.01");
    }
}
void modelsMeasureAtOnce() {
    std::cout<<"TEST each amplifier's loudness on the reference recording, measured by several threads at once\n";
    const auto& amps=amplifiers();
    std::vector<std::future<std::pair<int,NampliviModelLoudness>>> runs;
    for(int copy=0;copy<2;++copy)for(const auto& amp:amps)runs.push_back(std::async(std::launch::async,[&amp] {
        NampliviModelLoudness out{};const int status=measure(modelFile(amp.path),out);return std::pair(status,out);
    }));
    std::vector<NampliviModelLoudness> results;
    for(auto& run:runs) {const auto [status,out]=run.get();check(status==NAMPLIVI_OK,"a measurement among others succeeds");results.push_back(out);}
    for(size_t i=0;i<amps.size();++i) {
        const auto& first=results[i];
        std::cout<<"LOUDNESS "<<amps[i].name<<": "<<first.loudnessDb<<" dB\n";
        check(first.failure==0 && first.reference==1 && std::abs(first.loudnessDb-amps[i].loudness)<.1,"the loudness of the model's output on the reference");
        check(results[i+amps.size()].loudnessDb==first.loudnessDb,"two threads measure the same model alike");
    }
    auto small=modelFile(amps[0].path);small["submodel"]=0;
    const auto size=measured(small);
    Handle e;ok(namplivi_offline(e.h,48000,64));load(e.h,Json::array({node(small)}),1);
    const auto info=namoutputtest::info(e.h)["nodes"][0]["normalization"];
    check(size.loudnessDb!=results[0].loudnessDb && info["loudnessDb"]==size.loudnessDb,"the size a block plays is the one measured, whatever the chain's block");
    NampliviModelLoudness untouched{};std::memset(&untouched,0xa5,sizeof(untouched));const auto before=untouched;
    auto changed=small;changed["sha256"]=std::string(64,'0');
    check(measure(changed,untouched)==NAMPLIVI_ERROR && measure(asset(fixtures(),"44100"),untouched)==NAMPLIVI_ERROR
        && std::memcmp(&before,&untouched,sizeof(before))==0,"a changed file and a model at 44.1 kHz are refused, the result untouched");
    check(measured(asset(fixtures(),"unknown-rate")).failure==0,"a model without a sample rate is measured without consent");
}

// The plan carries a loudness no measurement gives, so that what the engine corrects by tells where
// it comes from.
void aPlanCarriesAStoredLoudness() {
    std::cout<<"TEST a loudness stored in the plan is taken as it is, one of another reference measured again\n";
    check(namplivi_loudness_reference()==namplivi::ReferenceVersion,"the reference's version is read without a measurement");
    const auto model=asset(fixtures(),"fir");
    auto normalization=[&](const Json& stored) {
        auto carried=model;if(!stored.is_null())carried["measured"]=stored;
        Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array({node(carried)}),1);
        return namoutputtest::info(e.h)["nodes"][0]["normalization"];
    };
    auto value=[](uint32_t reference,int failure,Json loudness) {return Json{{"reference",reference},{"failure",failure},{"loudnessDb",std::move(loudness)}};};
    constexpr auto reference=namplivi::ReferenceVersion;
    const auto real=normalization(Json());
    check(real["availability"]==0 && real["loudnessDb"]!=-12.5,"without a stored value the engine measures");
    const auto stored=normalization(value(reference,0,-12.5));
    check(stored["loudnessDb"]==-12.5 && stored["correctionDb"]==-5.5,"the stored loudness is the one corrected by");
    check(stored["stored"]==true && real["stored"]==false && normalization(real["measured"])["loudnessDb"]==real["loudnessDb"],
        "the snapshot says where the loudness comes from, and gives it as a plan carries it");
    for(int failure:{1,2})check(normalization(value(reference,failure,0))["reason"].is_string(),"a stored failure gives its reason");
    check(normalization(value(reference,0,-90))["availability"]==3,"a stored loudness out of range is refused");
    for(const Json& other:{value(reference+1,0,-12.5),value(reference,0,"loud"),value(reference,7,-12.5),Json("loud")})
        check(normalization(other)==real,"another reference, or a value that is none, is measured again");
    Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,Json::array({node(model)}),1);
    auto loads=[&] {NampliviParameterTelemetry t{};ok(namplivi_parameter_poll(e.h,&t,sizeof(t)));return t.modelLoads;};
    const auto before=loads();
    auto carried=model;carried["measured"]=value(reference,0,-12.5);
    load(e.h,Json::array({node(carried)}),2);
    check(loads()==before,"a block already loaded is not loaded again for a loudness that arrives");
}

#ifdef NAMPLIVI_GUITAR_RECORDINGS
constexpr double RecordingRate=44100;
// The worst of the four guitars measures 3.45 dB; the rest is room for another machine's arithmetic.
constexpr double SpreadBound=3.6;
// The clean amplifier rises by 9.42 dB for 12 dB more guitar, the saturated one by 0.13.
constexpr double RiseGap=9;
// A recorded note, mono 16-bit at 44.1 kHz.
std::vector<float> recordedNote(const std::filesystem::path& path) {
    std::vector<float> samples;
    std::ifstream file(path,std::ios::binary);const std::vector<uint8_t> bytes((std::istreambuf_iterator<char>(file)),{});
    const auto u16=[&](size_t i) {return uint32_t(bytes.at(i))|uint32_t(bytes.at(i+1))<<8;};
    const auto u32=[&](size_t i) {return u16(i)|u16(i+2)<<16;};
    for(size_t at=12;at+8<=bytes.size();) {
        const std::string id(bytes.begin()+static_cast<std::ptrdiff_t>(at),bytes.begin()+static_cast<std::ptrdiff_t>(at)+4);const uint32_t size=u32(at+4);
        if(id=="fmt ")check(u16(at+8)==1 && u16(at+10)==1 && u32(at+12)==uint32_t(RecordingRate) && u16(at+22)==16,"mono 16-bit PCM at 44.1 kHz");
        if(id=="data")for(size_t i=0;i+1<size;i+=2)samples.push_back(float(int16_t(uint16_t(u16(at+8+i))))/32768.f);
        at+=8+size+(size&1);
    }
    return samples;
}
// The notes of one guitar and pickup, end to end in the order of their
// names, brought to -36 dBFS RMS, the level of the reference recording.
std::vector<float> recording(const std::filesystem::path& folder) {
    std::vector<std::filesystem::path> files;
    for(const auto& entry:std::filesystem::directory_iterator(folder))if(entry.path().extension()==".wav")files.push_back(entry.path());
    std::sort(files.begin(),files.end());
    std::vector<float> samples;
    for(const auto& path:files) {const auto note=recordedNote(path);samples.insert(samples.end(),note.begin(),note.end());}
    double sum=0;for(float v:samples)sum+=double(v)*v;
    check(sum>0,"a recording with sound");
    const double gain=std::pow(10.0,-36.0/20)/std::sqrt(sum/double(samples.size()));
    for(float& v:samples)v=static_cast<float>(v*gain);
    return samples;
}
// The loudness of each input through one amplifier in Normalized, each after half a second of
// silence; the engine brings the recordings' rate to the chain's.
std::vector<double> loudnessThrough(const std::filesystem::path& model,const std::vector<std::vector<float>>& inputs) {
    Handle e;ok(namplivi_offline(e.h,RecordingRate,128));
    auto amp=node(modelFile(model));amp["parameters"]={{"nam.output.mode",1}};
    load(e.h,Json::array({amp}),1);ok(namplivi_mute(e.h,0));
    std::vector<double> result;
    for(const auto& input:inputs) {
        render(e.h,std::vector<float>(static_cast<size_t>(RecordingRate/2),0.f));
        const auto out=render(e.h,input);result.push_back(namplivi::kWeightedLoudness(std::span<const float>(out),RecordingRate));
    }
    check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"the amplifier renders without fault or allocation");
    return result;
}
void amplifiersComeOutAlikeOnOtherGuitars() {
    std::cout<<"TEST Normalized brings four amplifiers close on four guitars the reference does not hold\n";
    std::vector<std::filesystem::path> folders;
    for(const auto& entry:std::filesystem::directory_iterator(NAMPLIVI_GUITAR_RECORDINGS))if(entry.is_directory())folders.push_back(entry.path());
    std::sort(folders.begin(),folders.end());
    check(folders.size()==4,"four guitars");
    std::vector<std::vector<float>> inputs;for(const auto& folder:folders)inputs.push_back(recording(folder));
    std::vector<std::future<std::vector<double>>> runs;
    for(const auto& amp:amplifiers())runs.push_back(std::async(std::launch::async,[&] {return loudnessThrough(amp.path,inputs);}));
    std::vector<std::vector<double>> levels;for(auto& run:runs)levels.push_back(run.get());
    double worst=0;
    for(size_t guitar=0;guitar<folders.size();++guitar) {
        double low=std::numeric_limits<double>::infinity(),high=-low;
        std::cout<<"GUITAR "<<utf8(folders[guitar].filename())<<":";
        for(size_t amp=0;amp<levels.size();++amp) {
            const double level=levels[amp][guitar];low=std::min(low,level);high=std::max(high,level);
            std::cout<<" "<<amplifiers()[amp].name<<" "<<level<<",";
        }
        std::cout<<" spread "<<high-low<<" dB\n";worst=std::max(worst,high-low);
    }
    std::cout<<"SPREAD worst "<<worst<<" dB\n";
    check(worst<=SpreadBound,"the four amplifiers come out within the spread bound on every guitar");
}
void aHotterGuitarStillRaisesTheCleanMore() {
    std::cout<<"TEST the same notes 12 dB hotter raise a clean amplifier far more than a saturated one, Normalized\n";
    const auto soft=recording(std::filesystem::path(NAMPLIVI_GUITAR_RECORDINGS)/"fender-strat-neck-sc");
    auto hot=soft;for(float& v:hot)v*=3.9810717f;
    const auto& amps=amplifiers();
    auto run=[&](size_t i) {return std::async(std::launch::async,[&,i] {const auto l=loudnessThrough(amps[i].path,{soft,hot});return l[1]-l[0];});};
    auto first=run(0),second=run(1);const double clean=first.get(),distorted=second.get();
    std::cout<<"RISE clean "<<clean<<" dB, distorted "<<distorted<<" dB\n";
    check(clean-distorted>=RiseGap,"the correction leaves each amplifier its own reaction to the guitar");
}
#endif
}
void normalizationTests() {
    normalizationtest::kWeightingIsTheStandards();
    normalizationtest::modelsMeasureAtOnce();
    normalizationtest::aPlanCarriesAStoredLoudness();
#ifdef NAMPLIVI_GUITAR_RECORDINGS
    normalizationtest::amplifiersComeOutAlikeOnOtherGuitars();
    normalizationtest::aHotterGuitarStillRaisesTheCleanMore();
#endif
    std::cout<<"PASS Normalized from the model's measured loudness\n";
}
