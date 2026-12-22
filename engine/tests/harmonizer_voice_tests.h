// The harmonizer's voice through the engine: its glide from one note to the next, its tone,
// its formants, its notes recognized on the chain's input.
namespace harmonizervoicetest {
using namespace harmonizertest;
Json with(Json parameters,const char* id,double value) {parameters[id]=value;return parameters;}
// The voice's pitch every 10 ms from `from` to `to` seconds of `v`, read over the 40 ms before each point.
std::vector<double> path(const std::vector<float>& v,double from,double to) {
    std::vector<double> notes;
    for(double t=from;t<=to+1e-9;t+=.01)notes.push_back(noteAt(v,static_cast<size_t>(t*Rate),Rate));
    return notes;
}
void theVoiceGlidesToItsNewNote() {
    std::cout<<"TEST with a glide the voice goes from its note to the next one in the time set; at 0 it jumps\n";
    // E then F sharp in E minor, a third above: G, then A.
    const auto in=bent([](double t) {return t<1.5 ? 64. : 66.;},3);
    const auto played=[&](double glide) {return Player(Json::array({harmonizertest::node(with(settings(E,Minor,3,Above),"harmonizer.glide.ms",glide))})).play(in);};
    const auto jump=played(0),slow=played(300);
    const auto jumped=path(jump,1.4,2.2),glided=path(slow,1.4,2.2);
    for(size_t k=0;k<glided.size();++k)std::cout<<"HARMONIZER at "<<1.4+.01*double(k)<<" s: jump "<<jumped[k]<<", glide of 300 ms "<<glided[k]<<"\n";
    // Before the change, on G; well after it, on A.
    check(std::abs(glided[5]-67)<.2 && std::abs(jumped[5]-67)<.2,"on G before the change");
    check(std::abs(glided.back()-69)<.2 && std::abs(jumped.back()-69)<.2,"on A at the end");
    // At 0 the voice is on A once the 40 ms read have passed the change and its recognition.
    check(std::abs(jumped[20]-69)<.2,"at 0, on A 100 ms after the change");
    // With 300 ms the voice rises steadily: from an eighth to seven eighths of the way in 225 ms, never
    // falling back on the way. Read from 160 ms on, once the 40 ms read no longer straddle the change.
    const auto reached=[&](double note) {for(size_t k=16;k<glided.size();++k)if(glided[k]>=note)return 10.*double(k);return 1e9;};
    const double rise=reached(68.75)-reached(67.25);
    bool steady=true;for(size_t k=17;k<glided.size();++k)steady&=glided[k]>=glided[k-1]-.01;
    std::cout<<"HARMONIZER glide of 300 ms: from 67.25 to 68.75 in "<<rise<<" ms\n";
    check(std::abs(rise-225)<=20,"from one note to the other in the time set");check(steady,"never falling back");
    const auto steepest=[](const std::vector<float>& v) {float most=0;for(size_t i=1;i<v.size();++i)most=std::max(most,std::abs(v[i]-v[i-1]));return most;};
    std::cout<<"HARMONIZER glide of 300 ms: steepest step "<<steepest(slow)<<", of the notes "<<steepest(in)<<"\n";
    check(steepest(slow)<1.6f*steepest(in)*1.26f,"no step");
}
void aGlideThroughAPhraseHasNoStep() {
    std::cout<<"TEST through a phrase of notes, gliding, the voice has no step\n";
    size_t at=0;std::vector<double> notes;for(double t=0;t<10;t+=.11+.0137*double(at++%7))notes.push_back(t);
    const auto phrase=bent([&](double t) {const auto k=std::upper_bound(notes.begin(),notes.end(),t)-notes.begin();return std::array<double,4>{60,67,62,52}[static_cast<size_t>(k%4)];},10);
    const auto steepest=[](const std::vector<float>& v) {float most=0;for(size_t i=1;i<v.size();++i)most=std::max(most,std::abs(v[i]-v[i-1]));return most;};
    for(const double glide:{40.,150.,1000.}) {
        const auto out=Player(Json::array({harmonizertest::node(with(settings(C,Major,3,Above),"harmonizer.glide.ms",glide))})).play(phrase);
        std::cout<<"HARMONIZER phrase gliding "<<glide<<" ms: steepest step "<<steepest(out)<<", of the notes "<<steepest(phrase)<<"\n";
        check(steepest(out)<1.6f*steepest(phrase)*1.26f,"no step through a phrase");
    }
}
void aNoteAfterARestStartsOnItsOwnVoice() {
    std::cout<<"TEST gliding, the first note and a note after a rest start on their own voice\n";
    // C major, a third above, a glide of 1000 ms: D, which gives F, then E, which gives G, a rest, then C,
    // which gives E. Gliding from the voice before, D would start from the tonic's interval, a semitone
    // high, and C from E's, a semitone low.
    std::vector<float> in=string(62,.6);
    for(const auto& part:{string(64,.6),std::vector<float>(static_cast<size_t>(.3*Rate),0),string(60,.8)})in.insert(in.end(),part.begin(),part.end());
    const auto out=Player(Json::array({harmonizertest::node(with(settings(C,Major,3,Above),"harmonizer.glide.ms",1000))})).play(in);
    struct Onset {const char* what;double at,expected;};
    for(const auto& [what,onset,expected]:{Onset{"the first note, D",0,65},Onset{"C after the rest",1.5,64}}) {
        const auto early=noteAt(out,static_cast<size_t>((onset+.12)*Rate),Rate),later=noteAt(out,static_cast<size_t>((onset+.3)*Rate),Rate);
        std::cout<<"HARMONIZER gliding, "<<what<<": "<<early<<" 120 ms in, "<<later<<" 300 ms in, for "<<expected<<"\n";
        check(std::abs(early-expected)<.2 && std::abs(later-expected)<.2,"on its own voice from its start");
    }
}
// Whether the engine refuses a harmonizer at these settings.
bool refused(const Json& parameters) {
    Handle h;ok(namplivi_offline(h.h,Rate,128));ok(namplivi_cancel(h.h,1));return submit(h.h,Json::array({harmonizertest::node(parameters)}),1)==NAMPLIVI_ERROR;
}
void aGlideOutOfRangeIsRefused() {
    std::cout<<"TEST a glide below 0 or above 1000 ms is refused\n";
    check(!refused(with(settings(0,0,3,0),"harmonizer.glide.ms",1000)),"1000 ms accepted");
    check(refused(with(settings(0,0,3,0),"harmonizer.glide.ms",-1)) && refused(with(settings(0,0,3,0),"harmonizer.glide.ms",1000.5)),"refused");
}
// A string with sixteen partials, the highest ones more than 5 kHz up.
std::vector<float> rich(int note,double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));double phase=0;
    for(size_t i=0;i<v.size();++i) {phase+=2*Pi*hertz(note)/Rate;double x=0;for(int k=1;k<=16;++k)x+=std::sin(k*phase)/k;v[i]=static_cast<float>(.05*x);}
    return v;
}
double decibels(const std::vector<float>& v,double hz) {return 20*std::log10(tone(v,hz));}
void theToneDarkensOrBrightensTheVoiceAlone() {
    std::cout<<"TEST the voice's tone lowers or raises its highs and leaves its body; the guitar does not change\n";
    const auto in=rich(64,2);
    const auto played=[&](double tone,double mix) {return Player(Json::array({harmonizertest::node(with(settings(E,Minor,3,Above,mix),"harmonizer.tone.db",tone))})).play(in);};
    // The voice is G, a third above E: its fundamental and its twelfth partial, near 4.7 kHz.
    const double body=hertz(67),high=12*hertz(67);
    const auto plain=played(0,100),dark=played(-12,100),bright=played(12,100);
    const auto change=[&](const std::vector<float>& v,double hz) {return decibels(v,hz)-decibels(plain,hz);};
    std::cout<<"HARMONIZER voice at -12 dB: body "<<change(dark,body)<<" dB, highs "<<change(dark,high)<<" dB; at +12 dB: body "
        <<change(bright,body)<<" dB, highs "<<change(bright,high)<<" dB\n";
    check(change(dark,high)<-9 && change(bright,high)>9,"the highs lowered, raised");
    check(std::abs(change(dark,body))<1 && std::abs(change(bright,body))<1,"the body kept");
    // Halfway, the guitar's own partials, E's, beside the voice's.
    const auto both=played(0,50),darkBoth=played(-12,50),brightBoth=played(12,50);
    double worst=0;
    for(int k=1;k<=16;++k) {
        const double hz=k*hertz(64);
        worst=std::max({worst,std::abs(decibels(darkBoth,hz)-decibels(both,hz)),std::abs(decibels(brightBoth,hz)-decibels(both,hz))});
    }
    std::cout<<"HARMONIZER the guitar's sixteen partials beside the voice, the tone at either end: largest change "<<worst<<" dB\n";
    check(worst<.2,"the guitar unchanged");
}
// A guitar's body, reduced to two resonances over a floor: the envelope the formants follow.
double body(double hz) {return .15+1/(1+std::pow((hz-700)/150,2))+.7/(1+std::pow((hz-2600)/400,2));}
// A note of `note` with every partial up to 7 kHz, each at the level the body gives it.
std::vector<float> resonant(int note,double seconds) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));const double f=hertz(note);const int partials=static_cast<int>(7000/f);
    for(size_t i=0;i<v.size();++i) {double x=0;for(int k=1;k<=partials;++k)x+=body(k*f)*std::sin(2*Pi*k*f*double(i)/Rate);v[i]=static_cast<float>(.02*x);}
    return v;
}
// How far, in dB, the partials of the voice `note` in `v` lie from the body's envelope at their
// frequencies, from 300 Hz to `highest`, once their mean levels are matched: the root of the mean square.
// Each partial's level is the energy within half a partial of it: the pitch block's crossings spread
// the high partials over their neighbourhood.
double offEnvelope(const std::vector<float>& v,int note,double highest) {
    std::vector<double> off;const double f=hertz(note);
    const auto level=[&](double hz) {double energy=0;for(double at=hz-f/2;at<hz+f/2;at+=2)energy+=tone(v,at)*tone(v,at);return 10*std::log10(energy);};
    for(int k=1;k*f<=highest;++k)if(k*f>=300)off.push_back(level(k*f)-20*std::log10(body(k*f)));
    double mean=0;for(const double d:off)mean+=d/double(off.size());
    double square=0;for(const double d:off)square+=(d-mean)*(d-mean)/double(off.size());
    return std::sqrt(square);
}
void theFormantsCorrectedKeepTheGuitarsEnvelope() {
    std::cout<<"TEST with its formants corrected the voice keeps the envelope of the guitar, a fifth and a sixth away\n";
    // A2 in A minor: a fifth above is E, a sixth above F, a sixth below C.
    constexpr int A=9;const auto in=resonant(45,2);
    struct Case {const char* what;int interval,direction,voice;};
    for(const auto& c:{Case{"a fifth above",5,Above,52},Case{"a sixth above",6,Above,53},Case{"a sixth below",6,Below,36}}) {
        const auto played=[&](bool corrected) {
            return Player(Json::array({harmonizertest::node(with(settings(A,Minor,c.interval,c.direction),"harmonizer.formants",corrected ? 1 : 0))})).play(in);
        };
        // Up to 6 kHz, and below the highest partial a voice lower than the note still has.
        const double highest=std::min(6000.,6500*hertz(c.voice)/hertz(45));
        const double plain=offEnvelope(played(false),c.voice,highest),corrected=offEnvelope(played(true),c.voice,highest);
        std::cout<<"HARMONIZER "<<c.what<<": the voice off the guitar's envelope by "<<plain<<" dB, corrected by "<<corrected<<" dB\n";
        check(corrected<3 && corrected<.5*plain,"the guitar's envelope kept");
    }
}
// When the voice's pitch, read every millisecond from `from` to `to` seconds, first reaches `note`.
double reaches(const std::vector<float>& v,double from,double to,double note) {
    for(double t=from;t<=to;t+=.001)if(noteAt(v,static_cast<size_t>(t*Rate),Rate)>=note)return t;
    return 1e9;
}
Json clean(Json parameters,bool on) {return with(std::move(parameters),"harmonizer.detect.clean",on ? 1 : 0);}
void aDelayBeforeTheHarmonizerDoesNotShiftTheNoteHeardOnTheCleanSound() {
    std::cout<<"TEST on the clean sound the note heard is the one reaching the block, two Pitch shifters of 60 ms before it\n";
    // E then F sharp in E minor, a third above: G, then A. Two shifters at 0 semitones delay the sound by
    // 62 ms without changing its note.
    const auto in=bent([](double t) {return t<1.5 ? 64. : 66.;},3);
    const auto played=[&](bool on) {
        return Player(Json::array({pitchtest::block(0,60,100,"late"),pitchtest::block(0,60,100,"later"),harmonizertest::node(clean(settings(E,Minor,3,Above),on))})).play(in);
    };
    const auto received=played(false),onClean=played(true);
    const double heard=reaches(received,1.5,2.,68),cleanHeard=reaches(onClean,1.5,2.,68);
    std::cout<<"HARMONIZER behind 62 ms of Pitch shifters the voice reaches A flat at "<<heard<<" s on the sound received, "<<cleanHeard<<" s on the clean sound\n";
    check(heard<2 && std::abs(cleanHeard-heard)<=.002,"the clean sound heard as late as the sound received");
}
void inALaneTheCleanSoundIsTheChainsInput() {
    std::cout<<"TEST in a lane, on the clean sound, the note heard is the chain's input, before the blocks in series and in the lane\n";
    // E held, raised 3 semitones to G before the section. In E minor, a third above: on G, B; on the
    // chain's E, G's own shift of 3 semitones, A sharp.
    const auto in=string(64,2);
    const auto played=[&](bool on) {
        const auto lane=pitchtest::lane("lane",Json::array({pitchtest::block(0,60,100,"late"),harmonizertest::node(clean(settings(E,Minor,3,Above),on))}));
        return Player(Json::array({pitchtest::block(3,30,100,"raised"),pitchtest::section(Json::array({lane}))})).play(in);
    };
    const auto [received,receivedCents]=loudest(played(false),70);const auto [onClean,cleanCents]=loudest(played(true),70);
    std::cout<<"HARMONIZER in a lane, the voice on the sound received "<<received<<", on the clean sound "<<onClean<<"\n";
    check(received==71 && onClean==70,"the chain's input heard");
}
#ifdef NAMPLIVI_GUITAR_RECORDINGS
// The note the harmonizer recognizes, read every 10 ms as `in` plays through `chain`: how soon after the
// attack it is `played`, in ms, and for how many ms it is another one, from the attack to 800 ms after it.
std::pair<double,double> recognized(const Json& chain,const std::vector<float>& in,int played,double onsetMs) {
    Player player(chain,44100);double right=-1,wrong=0;
    for(size_t at=0;at+441<=in.size();at+=441) {
        player.play(std::vector<float>(in.begin()+static_cast<std::ptrdiff_t>(at),in.begin()+static_cast<std::ptrdiff_t>(at+441)));
        const double ms=double(at+441)/44.1-onsetMs;if(ms<0 || ms>800)continue;
        int32_t note=0;ok(namplivi_harmonizer_note(player.e.h,"voice",5,&note));
        if(note==played && right<0)right=ms;
        if(note>=0 && note!=played)wrong+=10;
    }
    return {right,wrong};
}
void behindADistortionTheCleanSoundGivesTheNoteAsSoonAndAsRight() {
    std::cout<<"TEST behind a strong distortion, on the clean sound, the 48 recorded notes are recognized as soon and as right as without it\n";
    std::vector<std::filesystem::path> files;
    for(const auto& entry:std::filesystem::recursive_directory_iterator(NAMPLIVI_GUITAR_RECORDINGS))if(entry.path().extension()==".wav")files.push_back(entry.path());
    std::sort(files.begin(),files.end());check(files.size()==48,"the 48 notes");
    const auto amp=::node(normalizationtest::modelFile(repository()/"fixtures/amps/peavey-5150.nam"),"amp");
    double received[2]{},onClean[2]{},plain[2]{};int missed=0;
    for(const auto& path:files) {
        const auto in=normalizationtest::recordedNote(path);auto xml=path;xml.replace_extension(".xml");
        const int played=static_cast<int>(harmonizertest::annotated(xml,"pitch"));const double onset=harmonizertest::annotated(xml,"onsetSec")*1000;
        const auto voice=[&](bool distorted,bool on) {
            auto chain=Json::array({harmonizertest::node(clean(settings(played%12,Minor,3,Above),on))});
            if(distorted)chain.insert(chain.begin(),amp);
            return recognized(chain,in,played,onset);
        };
        const auto alone=voice(false,false),behind=voice(true,false),clean=voice(true,true);
        std::cout<<"HARMONIZER recorded "<<played<<": without distortion at "<<alone.first<<" ms, wrong "<<alone.second<<" ms; behind it on the sound received at "
            <<behind.first<<" ms, wrong "<<behind.second<<" ms; on the clean sound at "<<clean.first<<" ms, wrong "<<clean.second<<" ms\n";
        missed+=behind.first<0;
        check(clean.first>=0 && clean.first<=alone.first && clean.second<=alone.second,"as soon and as right as without the distortion");
        const auto worst=[](double* into,const std::pair<double,double>& taken) {into[0]=std::max(into[0],taken.first);into[1]=std::max(into[1],taken.second);};
        worst(plain,alone);worst(received,behind);worst(onClean,clean);
    }
    std::cout<<"HARMONIZER recorded, at worst: without distortion at "<<plain[0]<<" ms, wrong "<<plain[1]<<" ms; behind it on the sound received at "<<received[0]
        <<" ms, wrong "<<received[1]<<" ms, "<<missed<<" never; on the clean sound at "<<onClean[0]<<" ms, wrong "<<onClean[1]<<" ms\n";
}
#endif
void aToneOutOfRangeIsRefused() {
    std::cout<<"TEST a tone beyond 12 dB either way is refused\n";
    check(!refused(with(settings(0,0,3,0),"harmonizer.tone.db",-12)) && !refused(with(settings(0,0,3,0),"harmonizer.tone.db",12)),"12 dB accepted");
    check(refused(with(settings(0,0,3,0),"harmonizer.tone.db",12.5)) && refused(with(settings(0,0,3,0),"harmonizer.tone.db",-12.5)),"refused");
}
}
void harmonizerVoiceTests() {
    using namespace harmonizervoicetest;
    theVoiceGlidesToItsNewNote();aGlideThroughAPhraseHasNoStep();aNoteAfterARestStartsOnItsOwnVoice();aGlideOutOfRangeIsRefused();
    theToneDarkensOrBrightensTheVoiceAlone();aToneOutOfRangeIsRefused();
    theFormantsCorrectedKeepTheGuitarsEnvelope();
    aDelayBeforeTheHarmonizerDoesNotShiftTheNoteHeardOnTheCleanSound();inALaneTheCleanSoundIsTheChainsInput();
#ifdef NAMPLIVI_GUITAR_RECORDINGS
    behindADistortionTheCleanSoundGivesTheNoteAsSoonAndAsRight();
#endif
    std::cout<<"PASS harmonizer voice: the glide, the tone, the formants, the clean sound\n";
}
