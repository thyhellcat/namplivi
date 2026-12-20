#include "lane_mixer.h"

Json aLane(const std::string& id,const Json& children,Json controls=Json::object()) {
    return {{"id",id},{"kind",2},{"bypassed",false},{"children",children},{"parameters",controls}};
}
Json aParallel(const Json& lanes,const std::string& id="parallel") {
    return {{"id",id},{"kind",1},{"bypassed",false},{"children",lanes}};
}
Json aGain(const std::string& id) {auto value=node(nullptr,id);value["processor"]=1;return value;}
Json aSnapshot(const Json& board) {
    Json result=Json::array();
    auto visit=[&](auto&& self,const Json& entries)->void {
        for(const auto& entry:entries) {
            result.push_back({{"id",entry["id"]},{"parameters",entry.value("parameters",Json::object())}});
            if(entry.contains("children"))self(self,entry["children"]);
        }
    };visit(visit,board);return result;
}
std::array<std::vector<float>,2> aStereo(uint64_t h,const std::vector<float>& input,int chunk=8192) {
    std::array<std::vector<float>,2> output{std::vector<float>(input.size()),std::vector<float>(input.size())};
    for(size_t offset=0;offset<input.size();) {
        const auto count=static_cast<uint32_t>(std::min(input.size()-offset,static_cast<size_t>(chunk)));
        ok(namplivi_process_stereo(h,input.data()+offset,output[0].data()+offset,output[1].data()+offset,count));offset+=count;
    }return output;
}
void aLaneMixerTests() {
    std::cout<<"TEST lane mixer fractional delay, latency compensation, transitions and limits\n";
    for(double rate:{8000,44100,48000,192000}) {
        namplivi::NodeParameters p{};p[namplivi::LaneDelayMs]=1.5*1000/rate;
        namplivi::LaneMixer mixer({rate,128,2},p);
        std::array<double,128> l{},r{},ol{},orr{};l[0]=1;r[0]=-1;
        const double* input[]{l.data(),r.data()};double* output[]{ol.data(),orr.data()};
        check(mixer.process({input,output,2,128},p),"fractional mixer process");
        // The cubic through four neighbours, read half-way between the middle ones.
        constexpr std::array<double,4> half{-1./16,9./16,9./16,-1./16};
        for(int i=0;i<128;++i) {const double wanted=i<4 ? half[i] : 0;
            check(std::abs(ol[i]-wanted)<1e-12 && std::abs(orr[i]+wanted)<1e-12,"fractional impulse oracle independent on both channels");}
        // Under one frame, no neighbour is ahead: the four are the latest ones.
        p[namplivi::LaneDelayMs]=.5*1000/rate;namplivi::LaneMixer latest({rate,128,2},p);
        check(latest.process({input,output,2,128},p),"mixer under one frame");
        constexpr std::array<double,4> first{5./16,15./16,-5./16,1./16};
        for(int i=0;i<128;++i)check(std::abs(ol[i]-(i<4 ? first[i] : 0))<1e-12,"a delay under one frame reads no sample to come");
        // Equalize a synthetic processor's four-sample latency on its faster
        // sibling; manual offset stays additional and is not compensated away.
        namplivi::NodeParameters slow{},fast{};slow[namplivi::LaneDelayMs]=4000/rate;fast[namplivi::LaneCompensationFrames]=4;
        namplivi::LaneMixer delayed({rate,128,2},slow),compensated({rate,128,2},fast);
        std::array<double,128> referenceL{},referenceR{};double* reference[]{referenceL.data(),referenceR.data()};
        check(delayed.process({input,reference,2,128},slow) && compensated.process({input,output,2,128},fast),"synthetic latency paths process");
        for(int i=0;i<128;++i)check(std::abs(referenceL[i]-ol[i])<1e-12 && std::abs(referenceR[i]-orr[i])<1e-12,"compensation aligns declared latency");
        fast[namplivi::LaneDelayMs]=1000/rate;namplivi::LaneMixer additional({rate,128,2},fast);
        check(additional.process({input,output,2,128},fast) && ol[5]==1 && orr[5]==-1,"manual offset added after automatic latency compensation");
        p={};p[namplivi::LaneDelayMs]=250;p[namplivi::LaneCompensationFrames]=namplivi::LaneMixer::maximumCompensation(rate);
        namplivi::LaneMixer maximum({rate,256,2},p);const int maximumDelay=static_cast<int>(rate*.25+p[namplivi::LaneCompensationFrames]);
        for(int offset=0;offset<maximumDelay+256;offset+=128) {
            l.fill(0);r.fill(0);if(offset==0){l[0]=1;r[0]=-1;}
            check(maximum.process({input,output,2,128},p),"maximum preallocated delay at every rate");
            for(int i=0;i<128;++i) {const double expected=offset+i==maximumDelay ? 1 : 0;
                check(ol[i]==expected && orr[i]==-expected,"maximum delay impulse and ring wrap preserve both channels");}
        }
        p[namplivi::LaneDelayMs]=250.001;check(!maximum.process({input,output,2,128},p),"out of bounds delay refused");
    }
    // A high note delayed by a fraction of a frame: its level, and how far it is from the note
    // itself that much later, against what two neighbours would give.
    for(double frames:{1.25,1.5,1.75,7.5})for(double hz:{5000.,10000.}) {
        namplivi::NodeParameters delayed{};delayed[namplivi::LaneDelayMs]=frames/48;
        namplivi::LaneMixer note({48000,128,2},delayed);
        const double w=2*3.14159265358979323846*hz/48000,part=frames-std::floor(frames);
        std::array<double,128> in{},left{},right{};const double* from[]{in.data(),in.data()};double* to[]{left.data(),right.data()};
        double level=0,wanted=0,residual=0;
        for(int block=0;block<40;++block) {
            for(int i=0;i<128;++i)in[i]=std::sin(w*(block*128+i));
            check(note.process({from,to,2,128},delayed),"a delayed note processes");
            if(block>0)for(int i=0;i<128;++i) {
                const double late=std::sin(w*(block*128+i-frames));
                level+=left[i]*left[i];wanted+=late*late;residual+=(left[i]-late)*(left[i]-late);
            }
        }
        const std::complex<double> linear=1-part+part*std::polar(1.,-w);
        const double loss=-10*std::log10(level/wanted),linearLoss=-20*std::log10(std::abs(linear));
        std::cout<<"DELAY of "<<frames<<" frames at "<<hz<<" Hz: loss "<<loss<<" dB, between two neighbours "<<linearLoss<<" dB\n";
        check(loss<linearLoss,"four neighbours lose less of a high note than two");
        check(std::sqrt(residual/wanted)<std::abs(linear-std::polar(1.,-w*part)),"and give a note nearer the delayed one");
    }
    namplivi::NodeParameters p{};namplivi::LaneMixer mixer({48000,128,2},p);
    std::array<double,128> l{},r{},ol{},orr{};const double* input[]{l.data(),r.data()};double* output[]{ol.data(),orr.data()};
    for(int block=0;block<4;++block) {
        if(block==2)p[namplivi::LaneDelayMs]=1; // 48 frames over 240 samples, no history reset.
        for(int i=0;i<128;++i) {l[i]=(block*128+i)*.001;r[i]=-l[i];}
        check(mixer.process({input,output,2,128},p),"delay glide processes");
        for(int i=0;i<128;++i) {
            const int absolute=block*128+i;const double delay=absolute<256 ? 0 : std::min(48.0,(absolute-255)*.2);
            const double wanted=(absolute-delay)*.001;
            check(std::abs(ol[i]-wanted)<1e-12 && std::abs(orr[i]+wanted)<1e-12,"delay transition begins immediately and keeps ring history");
        }
    }
    p[namplivi::LaneDelayMs]=0;
    check(!mixer.process({input,output,1,128},p) && !mixer.process({input,output,2,129},p),"lane channel and prepared block bounds");
    bool rejected=false;try {namplivi::LaneMixer bad({std::numeric_limits<double>::quiet_NaN(),128,2},p);}catch(const std::invalid_argument&){rejected=true;}
    check(rejected,"invalid lane rate rejected before allocation sizing");
}
void parallelTests(const Json& manifest) {
    std::cout<<"TEST parallel actual engine stereo levels phase solo parameters and prepared NAM channels\n";
    check((namplivi_features()&NAMPLIVI_FEATURE_PARALLEL)!=0,"parallel feature advertises realized engine");
    for(uint32_t block:{32,64,97,128,160,256}) {
        Handle e;ok(namplivi_offline(e.h,48000,block));
        auto board=Json::array({aParallel(Json::array({aLane("left",Json::array({aGain("a")})),aLane("right",Json::array({aGain("b")}))}))});
        load(e.h,board,900);ok(namplivi_mute(e.h,0));auto output=aStereo(e.h,alternating(4096,.1f,true),113);
        near(levelOf(output[0]),.2f,"two unity lanes sum at +6.02dB left");near(levelOf(output[1]),.2f,"two unity lanes sum at +6.02dB right");
        auto& left=board[0]["children"][0]["parameters"];auto& right=board[0]["children"][1]["parameters"];
        right["lane.invert"]=1;ok(parameters(e.h,aSnapshot(board),900));output=aStereo(e.h,alternating(2048,.1f));
        near(levelOf(output[0]),0,"opposite phases cancel left");near(levelOf(output[1]),0,"opposite phases cancel right");
        right=Json::object();left["lane.pan"]=-1;right["lane.pan"]=1;left["gain.db"]=-6.020599913279624;
        ok(parameters(e.h,aSnapshot(board),900));output=aStereo(e.h,alternating(2048,.2f));
        near(levelOf(output[0]),.1f,"left lane pan and half gain");near(levelOf(output[1]),.2f,"right lane remains independent");
        right["lane.solo"]=1;ok(parameters(e.h,aSnapshot(board),900));output=aStereo(e.h,alternating(2048,.2f));
        near(levelOf(output[0]),0,"solo excludes other lane");near(levelOf(output[1]),.2f,"solo lane remains audible");
        left["lane.solo"]=1;right["lane.mute"]=1;ok(parameters(e.h,aSnapshot(board),900));output=aStereo(e.h,alternating(2048,.2f));
        near(levelOf(output[0]),.1f,"multiple solos include every unmuted solo");near(levelOf(output[1]),0,"mute takes precedence on solo lane");
        auto before=parameterPoll(e.h);auto invalid=aSnapshot(board);invalid[0]["parameters"]["gain.db"]=0;
        check(parameters(e.h,invalid,900)==NAMPLIVI_ERROR,"section rejects block control");
        invalid=aSnapshot(board);invalid[1]["parameters"]["lane.pan"]=1.1;
        check(parameters(e.h,invalid,900)==NAMPLIVI_ERROR,"lane parameter batch rejects range atomically");
        check(parameterPoll(e.h).publishedSequence==before.publishedSequence && before.planBuilds==1 && before.modelLoads==0,"all container parameters use coherent mailbox without plan build");
        left=Json::object();right=Json::object();
        // A NAM following the stereo bus must retain separate input histories.
        board.push_back(node(asset(manifest,"half-scale"),"post"));left["lane.pan"]=-1;right["lane.pan"]=1;left["gain.db"]=-6.020599913279624;
        load(e.h,board,901);ok(namplivi_mute(e.h,0));output=aStereo(e.h,alternating(2048,.2f));
        near(levelOf(output[0]),.05f,"post-parallel NAM left mono instance");near(levelOf(output[1]),.1f,"post-parallel NAM right mono instance");
        check(parameterPoll(e.h).modelLoads==1,"stereo NAM counted as one logical block preparation");
        board[0]["children"][0]["children"].push_back(aGain("new"));load(e.h,board,902);ok(namplivi_mute(e.h,0));
        output=aStereo(e.h,alternating(2048,.2f));near(levelOf(output[0]),.05f,"surviving lane state across structural edit");
        check(parameterPoll(e.h).modelLoads==1,"stereo NAM retained across structural edit");
        board[0]["bypassed"]=true;load(e.h,board,903);ok(namplivi_mute(e.h,0));output=aStereo(e.h,alternating(2048,.2f));
        near(levelOf(output[0]),.1f,"bypassed split passes unchanged left");near(levelOf(output[1]),.1f,"bypassed mono split duplicates right for stereo successor");
        auto firBoard=Json::array({aParallel(Json::array({aLane("only",Json::array(),{{"lane.pan",1}})})),node(asset(manifest,"fir"),"fir-stereo")});
        ok(namplivi_offline(e.h,48000,block)); // The DC blocker forgets the chain before.
        load(e.h,firBoard,904);ok(namplivi_mute(e.h,0));output=aStereo(e.h,alternating(4096,.2f),113);
        check(std::all_of(output[0].begin()+1024,output[0].end(),[](float value){return value==0;}),"stereo FIR histories never leak right input into silent left at block boundaries");
        near(levelOf(output[1]),.175f,"retained single lane drives right FIR state");
        auto limitedBoard=Json::array({aParallel(Json::array({aLane("only",Json::array(),{{"gain.db",24}})}))});
        load(e.h,limitedBoard,905);ok(namplivi_mute(e.h,0));output=aStereo(e.h,alternating(2048,.9f));
        near(levelOf(output[0]),.944060876f,"final protection limits summed left");near(levelOf(output[1]),.944060876f,"final protection limits summed right");
        ok(namplivi_mute(e.h,1));output=aStereo(e.h,alternating(1,.9f));near(output[0][0],0,"emergency mutes stereo left immediately");near(output[1][0],0,"emergency mutes stereo right immediately");
        check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"parallel render has zero observed allocation free or fault");
    }
    aLaneMixerTests();
}
void parallelDelayTests() {
    Handle e;ok(namplivi_offline(e.h,48000,128));
    auto board=Json::array({aParallel(Json::array({aLane("lane",Json::array())}))});
    load(e.h,board,980);ok(namplivi_mute(e.h,0));aStereo(e.h,std::vector<float>(1024,0));
    board[0]["children"][0]["parameters"]["lane.delay.ms"]=1.5*1000/48000;
    board[0]["parameters"]={{"parallel.compensate",0}};
    ok(parameters(e.h,aSnapshot(board),980));aStereo(e.h,std::vector<float>(1024,0));
    std::vector<float> impulse(512,0);impulse[0]=.2f;auto output=aStereo(e.h,impulse,7);
    std::vector<float> wanted(512,0);wanted[128]=wanted[131]=-.0125f;wanted[129]=wanted[130]=.1125f;wanted=centred(wanted);
    for(int i=0;i<512;++i) {const float expected=wanted[i];
        near(output[0][i],expected,"fractional delay through real engine and block adapter left");near(output[1][i],expected,"fractional delay through real engine and block adapter right");}
    check(parameterPoll(e.h).planBuilds==1 && parameterPoll(e.h).appliedSequence==2,"delay and compensation toggle do not rebuild plan");
    const auto sequence=parameterPoll(e.h).publishedSequence;auto invalid=aSnapshot(board);invalid[1]["parameters"]["lane.delay.ms"]=250.01;
    check(parameters(e.h,invalid,980)==NAMPLIVI_ERROR && parameterPoll(e.h).publishedSequence==sequence,"native delay range is transactionally bounded");
    check(poll(e.h).rtAllocations==0 && poll(e.h).faults==0,"live delay changes allocate nothing and remain finite");
}
// Notes of equal level and scattered phases, from silence.
std::vector<float> notes(size_t frames,std::initializer_list<double> hertz,double level) {
    std::vector<float> signal(frames);
    for(size_t i=0;i<frames;++i) {
        double value=0,phase=0;
        for(const double hz:hertz)value+=std::sin(2*3.14159265358979323846*hz*double(i)/48000+(phase+=1.7));
        signal[i]=static_cast<float>(value*level*std::min(1.,double(i)/480));
    }
    return signal;
}
double settledLevel(const std::vector<float>& signal) {
    constexpr size_t from=4800;double sum=0;
    for(size_t i=from;i<signal.size();++i)sum+=double(signal[i])*signal[i];
    return std::sqrt(sum/double(signal.size()-from));
}
void parallelAlignmentTests(const Json& manifest) {
    std::cout<<"TEST a section aligns the delay and the polarity of its lanes' models, and leaves what it does not know\n";
    // One lane with the fixture `name`, one without a block.
    const auto board=[&](const char* name,double box=1) {
        auto made=Json::array({aParallel(Json::array({aLane("amp",Json::array({node(asset(manifest,name),"model")})),aLane("direct",Json::array())}))});
        made[0]["parameters"]={{"parallel.compensate",box}};return made;
    };
    const auto play=[&](const Json& plan,const std::vector<float>& input) {
        Handle e;ok(namplivi_offline(e.h,48000,128));load(e.h,plan,1);ok(namplivi_mute(e.h,0));
        aStereo(e.h,std::vector<float>(1024,0)); // The sound is let in by a ramp.
        auto output=aStereo(e.h,input);check(output[0]==output[1],"both channels alike");
        check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"rendered without fault or allocation");
        return output[0];
    };
    const auto input=notes(24000,{90,310,700,1410,2820,5100,9300,15000},.02);
    // The input, `late` frames after the engine's block, times `gain`.
    const auto expected=[&](size_t late,double gain) {
        std::vector<float> wanted(input.size());
        for(size_t i=128+late;i<wanted.size();++i)wanted[i]=static_cast<float>(gain*input[i-128-late]);
        return centred(wanted);
    };
    const auto is=[&](const Json& plan,const std::vector<float>& wanted,const char* label) {
        const auto found=play(plan,input);
        for(size_t i=0;i<wanted.size();++i)near(found[i],wanted[i],label);
    };
    is(board("delayed"),expected(17,1.8),"a model 17 frames late and the direct sound add up whole at every note");
    is(board("delayed-inverted"),expected(17,1.8),"an inverted model as well");
    auto inverted=board("delayed-inverted");inverted[0]["children"][0]["parameters"]["lane.invert"]=1;
    is(inverted,expected(17,.2),"the lane's own inversion adds to the section's");
    const double whole=settledLevel(expected(17,1.8)),hollow=settledLevel(play(board("delayed",0),input));
    std::cout<<"SECTION aligned "<<whole<<", box unchecked "<<hollow<<"\n";
    check(hollow<.85*whole,"with the box unchecked the notes cancel in part");
    // Between two frames, the direct sound goes through the interpolation: each note alone.
    for(const double hz:{310.,2820.,5100.,9300.}) {
        const auto note=notes(24000,{hz},.1);
        const auto alone=[&](int lane) {
            auto solo=board("delayed-between-frames");solo[0]["children"][lane]["parameters"]["lane.solo"]=1;
            return settledLevel(play(solo,note));
        };
        const double sum=settledLevel(play(board("delayed-between-frames"),note)),parts=alone(0)+alone(1);
        std::cout<<"NOTE "<<hz<<" Hz, a model 20.5 frames late and the direct sound: "<<20*std::log10(sum/parts)<<" dB from their levels added\n";
        check(sum>.999*parts,"a delay between two frames leaves nothing hollow either");
    }
    for(const char* name:{"two-lobes","two-arrivals","half-scale"})
        check(play(board(name),input)==play(board(name,0),input),"a model whose delay is unknown, or none, plays sample for sample as without the box");
    auto series=board("delayed-inverted");auto& blocks=series[0]["children"][0]["children"];
    blocks.push_back(node(asset(manifest,"delayed-inverted"),"second"));
    is(series,expected(34,1.64),"two models in a row: their delays add up, their inversions cancel");
    blocks[1]["bypassed"]=true;is(series,expected(17,1.8),"a bypassed model counts for nothing");
    Handle e;ok(namplivi_offline(e.h,48000,128));auto live=board("delayed-inverted");
    load(e.h,live,1);ok(namplivi_mute(e.h,0));const auto note=notes(24000,{2820},.1);
    const auto level=[&](double box) {
        live[0]["parameters"]["parallel.compensate"]=box;ok(parameters(e.h,aSnapshot(live),1));
        return settledLevel(aStereo(e.h,note)[0]);
    };
    const double on=level(1);
    check(level(0)<.2*on && std::abs(level(1)-on)<1e-6 && parameterPoll(e.h).planBuilds==1,"the box acts on the section that plays");
    check(poll(e.h).faults==0 && poll(e.h).rtAllocations==0,"without fault or allocation");
}
void parallelTransitionTests() {
    Handle e;ok(namplivi_offline(e.h,48000,128));ok(namplivi_offline_schedule(e.h,1));
    auto board=Json::array({aParallel(Json::array({aLane("left",Json::array({aGain("a")})),aLane("right",Json::array({aGain("b")}))}))});
    load(e.h,board,950);ok(namplivi_mute(e.h,0));aStereo(e.h,alternating(2048,.1f,true));
    board[0]["children"][1]["parameters"]["lane.mute"]=1;ok(parameters(e.h,aSnapshot(board),950));
    auto transition=aStereo(e.h,alternating(512,.1f),1);for(auto& channel:transition)channel=levels(channel);
    for(int i=0;i<128;++i)near(transition[0][i],.2f,"lane mute leaves previously buffered samples intact");
    for(int i=128;i<368;++i) {const float expected=.2f-.1f*static_cast<float>(i-127)/240;
        near(transition[0][i],expected,"exact 5ms lane mute ramp left");near(transition[1][i],expected,"exact 5ms lane mute ramp right");}
    for(int i=0;i<500;++i) {board[0]["children"][0]["parameters"]["lane.pan"]=i==499 ? -1 : 1;ok(parameters(e.h,aSnapshot(board),950));}
    auto output=aStereo(e.h,alternating(512,.1f));near(levelOf(output[0]),.1f,"last dense lane target wins left");near(levelOf(output[1]),0,"last dense lane target wins right");
    auto changed=board;changed.push_back(aGain("new"));load(e.h,changed,951);
    check(submit(e.h,changed,951)==NAMPLIVI_BUSY,"parallel pending slot bounded");
    check(poll(e.h).muted,"rejected structural request keeps failure mute policy");ok(namplivi_mute(e.h,0));
    auto early=aStereo(e.h,alternating(256,.1f),1);early[0]=levels(early[0]);check(poll(e.h).appliedRevision==951,"parallel swap at the next block when no block has to leave");
    check(*std::min_element(early[0].begin(),early[0].end())>.0999f,"the lanes go on through the exchange");
    auto late=aStereo(e.h,alternating(768,.1f));
    near(levelOf(late[0]),.1f,"parallel structure reaches target");near(levelOf(late[1]),0,"parallel structure does not duplicate left onto right");
    ok(namplivi_collect(e.h));load(e.h,board,952);ok(namplivi_cancel(e.h,953));aStereo(e.h,alternating(1024,.1f));
    check(poll(e.h).appliedRevision==951,"cancelled parallel plan never replaces active");ok(namplivi_collect(e.h));
    load(e.h,board,954);ok(namplivi_stop(e.h));ok(namplivi_collect(e.h));check(parameterPoll(e.h).structureRevision==0,"stop frees pending parallel state without next block");
    ok(namplivi_offline(e.h,48000,128));auto invalid=board;invalid[0]["children"][0]["children"]=Json::array({aParallel(Json::array(),"nested")});
    ok(namplivi_cancel(e.h,955));check(submit(e.h,invalid,955)==NAMPLIVI_ERROR,"nested parallel audio explicitly refused");
    auto lanes=Json::array();for(int i=0;i<9;++i)lanes.push_back(aLane(std::to_string(i),Json::array()));
    check(submit(e.h,Json::array({aParallel(lanes)}),955)==NAMPLIVI_ERROR,"nine lanes exceed bounded capacity");
    lanes.erase(lanes.size()-1);load(e.h,Json::array({aParallel(lanes)}),956);ok(namplivi_mute(e.h,0));
    output=aStereo(e.h,alternating(2048,.01f));near(levelOf(output[0]),.08f,"eight empty dry lanes supported at capacity");
    std::array<float,8> in{},out{};out.fill(.3f);
    check(namplivi_process_stereo(e.h,in.data(),out.data(),out.data()+1,4)==NAMPLIVI_ERROR,"overlapping stereo outputs rejected");
    check(std::all_of(out.begin(),out.end(),[](float v){return v==.3f;}),"rejected stereo buffers untouched");
    std::cout<<"PASS parallel exact transitions, latest snapshot, pending saturation, cancellation and stop\n";
}
