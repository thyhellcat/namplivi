// The harmonizer through the engine: each note played gets the note its scale puts at the interval asked
// for, the mix goes from the original sound alone to the voice alone, and the delay it declares is its own.
#include "effects/harmonizer.h"
#include "tuner.h"
Json blockCosts(uint64_t h);
namespace harmonizertest {
using pitchtest::Player;using pitchtest::Rate;using pitchtest::Pi;using pitchtest::noise;using pitchtest::rms;using pitchtest::tone;
enum Scale { Major,Minor,Dorian,HarmonicMinor };
enum Direction { Above,Below };
constexpr int C=0,E=4;
// The lowest note the block can find, the start of the lowest note harmonized: every note found gets a voice.
constexpr int LowestFound=32;
Json settings(int tonic,int scale,int interval,int direction,double mix=100) {
    return {{"harmonizer.tonic",tonic},{"harmonizer.scale",scale},{"harmonizer.interval",interval},{"harmonizer.direction",direction},{"harmonizer.mix.percent",mix},
        {"harmonizer.lowest.note",LowestFound},{"harmonizer.just",0},{"harmonizer.reference.hz",440},
        {"harmonizer.glide.ms",0},{"harmonizer.tone.db",0},{"harmonizer.formants",0},{"harmonizer.detect.clean",0}};
}
Json with(Json parameters,const char* id,double value) {parameters[id]=value;return parameters;}
Json node(const Json& parameters) {return Json{{"id","voice"},{"kind",0},{"processor",12},{"bypassed",false},{"parameters",parameters}};}
Json block(int tonic,int scale,int interval,int direction,double mix=100) {return node(settings(tonic,scale,interval,direction,mix));}
void set(Player& player,const Json& parameters) {ok(::parameters(player.e.h,Json::array({Json{{"id","voice"},{"parameters",parameters}}}),player.revision));}
double hertz(double note) {return 440*std::pow(2.,(note-69)/12);}
// A string's sound, reduced to its first partials; `glide` gives the pitch, a MIDI number, at each second.
template<class Glide> std::vector<float> bent(Glide&& glide,double seconds,double level=.1) {
    std::vector<float> v(static_cast<size_t>(seconds*Rate));double phase=0;
    for(size_t i=0;i<v.size();++i) {
        phase+=2*Pi*hertz(glide(double(i)/Rate))/Rate;double x=0;for(int k=1;k<=5;++k)x+=std::sin(k*phase)/k;
        v[i]=static_cast<float>(level*x);
    }
    return v;
}
std::vector<float> string(int note,double seconds,double level=.1) {return bent([&](double) {return double(note);},seconds,level);}
// Which of the notes about `note` is loudest in the second half of `v`, and how far off it is, in cents.
std::pair<int,double> loudest(const std::vector<float>& v,int note) {
    int best=0;double cents=0,most=0;
    for(int other=note-12;other<=note+12;++other)for(double c=-48;c<=48;c+=2) {const double level=tone(v,hertz(other+c/100));if(level>most) {most=level;best=other;cents=c;}}
    return {best,cents};
}
// The pitch of the 40 ms before `end`, a MIDI number between two notes, 0 for none.
double noteAt(const std::vector<float>& v,size_t end,double rate) {
    const int longest=static_cast<int>(rate/50);std::vector<float> scratch(static_cast<size_t>(longest+2));
    const double hz=namplivi::tuner::yin(v.data()+end-2*longest,2*longest,static_cast<int>(rate/1500),longest,rate,scratch.data(),.0001);
    return hz>0 ? 69+12*std::log2(hz/440) : 0;
}
void theIntervalFollowsTheScale() {
    std::cout<<"TEST the interval of each degree of each scale, in semitones, above and below\n";
    struct Row {int scale,interval,direction;std::array<int,7> semitones;};
    // Read off a piano: C major from C, A minor from A, D dorian from D on the white keys; A harmonic
    // minor from A, the G sharp in place of G.
    const std::vector<Row> rows{
        {Major,3,Above,{4,3,3,4,4,3,3}},{Major,4,Above,{5,5,5,6,5,5,5}},{Major,5,Above,{7,7,7,7,7,7,6}},{Major,6,Above,{9,9,8,9,9,8,8}},
        {Major,3,Below,{-3,-3,-4,-3,-3,-4,-4}},{Major,4,Below,{-5,-5,-5,-5,-5,-5,-6}},{Major,5,Below,{-7,-7,-7,-6,-7,-7,-7}},{Major,6,Below,{-8,-9,-9,-8,-8,-9,-9}},
        {Minor,3,Above,{3,3,4,3,3,4,4}},{Minor,4,Above,{5,5,5,5,5,6,5}},{Minor,5,Above,{7,6,7,7,7,7,7}},{Minor,6,Above,{8,8,9,9,8,9,9}},
        {Minor,3,Below,{-4,-4,-3,-3,-4,-3,-3}},{Minor,4,Below,{-5,-6,-5,-5,-5,-5,-5}},{Minor,5,Below,{-7,-7,-7,-7,-7,-6,-7}},{Minor,6,Below,{-9,-9,-8,-9,-9,-8,-8}},
        {Dorian,3,Above,{3,3,4,4,3,3,4}},{Dorian,4,Above,{5,5,6,5,5,5,5}},{Dorian,5,Above,{7,7,7,7,7,6,7}},{Dorian,6,Above,{9,8,9,9,8,8,9}},
        {Dorian,3,Below,{-3,-4,-3,-3,-4,-4,-3}},{Dorian,4,Below,{-5,-5,-5,-5,-5,-6,-5}},{Dorian,5,Below,{-7,-7,-6,-7,-7,-7,-7}},{Dorian,6,Below,{-9,-9,-8,-8,-9,-9,-8}},
        {HarmonicMinor,3,Above,{3,3,4,3,4,4,3}},{HarmonicMinor,4,Above,{5,5,5,6,5,6,4}},{HarmonicMinor,5,Above,{7,6,8,7,7,7,6}},{HarmonicMinor,6,Above,{8,9,9,9,8,9,8}},
        {HarmonicMinor,3,Below,{-4,-3,-3,-3,-4,-3,-4}},{HarmonicMinor,4,Below,{-5,-6,-4,-5,-5,-5,-6}},{HarmonicMinor,5,Below,{-7,-7,-7,-6,-7,-6,-8}},{HarmonicMinor,6,Below,{-9,-9,-8,-9,-8,-8,-9}}};
    constexpr std::array<std::array<int,7>,4> White{{{60,62,64,65,67,69,71},{57,59,60,62,64,65,67},{62,64,65,67,69,71,72},{57,59,60,62,64,65,68}}};
    constexpr std::array<int,4> From{0,9,2,9};
    for(const auto& row:rows)for(int up=0;up<12;++up)for(size_t degree=0;degree<7;++degree)for(const int octave:{-24,0,24}) {
        const int tonic=(From[static_cast<size_t>(row.scale)]+up)%12,note=White[static_cast<size_t>(row.scale)][degree]+up+octave;
        check(namplivi::harmonizerSemitones(note,tonic,static_cast<namplivi::HarmonizerScale>(row.scale),row.interval,row.direction==Below)==row.semitones[degree],"the interval of the degree");
    }
    // F natural is no note of E minor: it goes as E does.
    check(namplivi::harmonizerSemitones(65,E,namplivi::HarmonizerScale::NaturalMinor,3,false)==3,"a note outside the scale takes the interval of the one under it");
    check(namplivi::harmonizerSemitones(59,C,namplivi::HarmonizerScale::Major,3,true)==-4 && namplivi::harmonizerSemitones(58,C,namplivi::HarmonizerScale::Major,3,false)==3,"and so does one before the tonic");
}
void theVoiceIsTheNoteExpected() {
    std::cout<<"TEST a held note comes out as the note of the scale at the interval asked for, at its frequency\n";
    struct Case {const char* what;int tonic,scale,interval,direction,played,expected;};
    for(const auto& c:std::vector<Case>{
        {"E minor, third above: E gives G",E,Minor,3,Above,64,67},{"E minor, third above: F sharp gives A",E,Minor,3,Above,66,69},
        {"C major, third above: C gives E",C,Major,3,Above,60,64},{"C major, third above: D gives F",C,Major,3,Above,62,65},
        {"E minor, third below: E gives C",E,Minor,3,Below,64,60},{"C major, sixth below: E gives G",C,Major,6,Below,64,55},
        {"E minor, fourth above: E gives A",E,Minor,4,Above,64,69},{"E minor, fifth above: E gives B",E,Minor,5,Above,64,71},
        {"E minor, third above: F, outside the scale, gives G sharp",E,Minor,3,Above,65,68},
        {"E dorian, third above: C sharp gives E",E,Dorian,3,Above,61,64},{"E dorian, sixth above: E gives C sharp",E,Dorian,6,Above,64,73},
        {"A harmonic minor, third above: E gives G sharp",9,HarmonicMinor,3,Above,64,68},{"A harmonic minor, fourth above: G sharp gives C",9,HarmonicMinor,4,Above,68,72},
        {"the low E",E,Minor,3,Above,40,43},{"the low D of a drop D",E,Minor,3,Above,38,42},{"the low B of a seven-string",E,Minor,3,Above,35,38},{"the lowest note taken, a G sharp",E,Major,3,Above,32,35},{"the highest E of 24 frets",E,Minor,3,Above,88,91}}) {
        const auto heard=loudest(Player(Json::array({block(c.tonic,c.scale,c.interval,c.direction)})).play(string(c.played,2)),c.played);
        std::cout<<"HARMONIZER "<<c.what<<": heard "<<heard.first<<", off by "<<heard.second<<" cents\n";
        check(heard.first==c.expected && std::abs(heard.second)<=5,c.what);
    }
}
void theMixGoesFromTheOriginalToTheVoice() {
    std::cout<<"TEST at 0 % the original sound alone, sample for sample at the delay declared; at 100 % the voice alone; halfway both, whole\n";
    const auto in=string(64,2);Player none(Json::array()),dry(Json::array({block(E,Minor,3,Above,0)}));
    const auto plain=none.play(in),original=dry.play(in);const size_t delay=dry.declared();
    check(delay==768,"16 ms");
    float worst=0;for(size_t i=delay;i<in.size();++i)worst=std::max(worst,std::abs(original[i]-plain[i-delay]));
    check(worst<1e-6f,"the original sound alone, at the delay declared");
    const auto voice=Player(Json::array({block(E,Minor,3,Above,100)})).play(in),both=Player(Json::array({block(E,Minor,3,Above,50)})).play(in);
    const auto level=[&](const std::vector<float>& v,int note) {return 20*std::log10(tone(v,hertz(note))/tone(in,hertz(64)));};
    std::cout<<"HARMONIZER mix 100: E "<<level(voice,64)<<" dB, G "<<level(voice,67)<<" dB; mix 50: E "<<level(both,64)<<" dB, G "<<level(both,67)<<" dB\n";
    check(level(voice,64)<-50 && std::abs(level(voice,67))<1,"the voice alone");check(std::abs(level(both,64))<1 && std::abs(level(both,67))<1,"both, whole");
}
void withoutANoteOnlyTheOriginalIsHeard() {
    std::cout<<"TEST while no note is recognised only the original sound is heard, at the level of the mix\n";
    const auto in=noise(1);Player none(Json::array());const auto plain=none.play(in);
    for(const auto& [mix,gain]:{std::pair{25.,1.f},{50.,1.f},{75.,.5f},{100.,0.f}}) {
        const auto out=Player(Json::array({block(E,Minor,3,Above,mix)})).play(in);
        float worst=0;for(size_t i=768;i<in.size();++i)worst=std::max(worst,std::abs(out[i]-gain*plain[i-768]));
        std::cout<<"HARMONIZER without a note, mix "<<mix<<": largest difference "<<worst<<"\n";check(worst<1e-6f,"no voice");
    }
}
void theVoiceComesAtTheDeclaredDelay() {
    std::cout<<"TEST the voice of a held note comes around the delay declared, which a section and the host count once\n";
    const size_t n=static_cast<size_t>(8*Rate);auto in=string(57,8);
    const auto swell=[](double frame) {return .6-.4*std::cos(2*Pi*2*frame/Rate);};
    for(size_t i=0;i<n;++i)in[i]*=static_cast<float>(swell(double(i)));
    for(const int direction:{Above,Below})for(const int interval:{3,6}) {
        Player player(Json::array({block(E,Minor,interval,direction)}));const auto out=player.play(in);
        double re=0,im=0;for(size_t i=n/4;i<n;++i) {const double e=double(out[i])*out[i],a=2*Pi*2*double(i-128)/Rate;re-=e*std::cos(a);im-=e*std::sin(a);}
        const double heard=std::atan2(im,re)/(2*Pi*2)*1000,declared=player.declared()/Rate*1000;
        std::cout<<"HARMONIZER delay, interval "<<interval<<(direction==Below ? " below" : " above")<<": heard "<<heard<<" ms, declared "<<declared<<" ms\n";
        check(std::abs(heard-declared)<7,"around the delay declared");
    }
    const auto sound=noise(1);const auto plain=Player(Json::array()).play(sound);
    Player beside(Json::array({pitchtest::section(Json::array({pitchtest::lane("a",Json::array({block(E,Minor,3,Above,0)})),pitchtest::lane("dry",Json::array())}))}));
    const auto out=beside.play(sound);float worst=0;for(size_t i=24000;i<sound.size();++i)worst=std::max(worst,std::abs(out[i]-2*plain[i-768]));
    check(beside.declared()==768 && worst<1e-5f,"the dry lane waits for the one that holds the harmonizer");
}
void theIntervalChangesWithTheNoteAndNotWithAVibrato() {
    std::cout<<"TEST the interval changes with the note and with the settings, without a step; a vibrato keeps it\n";
    const auto in=bent([](double t) {return t<1 ? 64. : 66.;},2);const auto out=Player(Json::array({block(E,Minor,3,Above)})).play(in);
    const std::vector<float> first(out.begin(),out.begin()+48000),second(out.begin()+48000,out.end());
    check(loudest(first,64).first==67 && loudest(second,66).first==69,"G on E, then A on F sharp");
    const auto steepest=[](const std::vector<float>& v) {float most=0;for(size_t i=1;i<v.size();++i)most=std::max(most,std::abs(v[i]-v[i-1]));return most;};
    std::cout<<"HARMONIZER steepest step "<<steepest(out)<<", of the notes "<<steepest(in)<<"\n";check(steepest(out)<1.6f*steepest(in)*1.26f,"no step");
    Player player(Json::array({block(E,Minor,3,Above)}));const auto held=string(64,1);player.play(held);
    set(player,settings(E,Minor,3,Below));check(loudest(player.play(held),64).first==60,"the direction changes while a note is held");
    set(player,settings(C,Major,6,Above));check(loudest(player.play(held),64).first==72,"and so do the tonic, the scale and the interval");
    // C, D and E follow each other for lengths that meet the voice at every point of its crossings.
    size_t at=0;std::vector<double> notes;for(double t=0;t<20;t+=.11+.0137*double(at++%7))notes.push_back(t);
    const auto phrase=bent([&](double t) {const auto k=std::upper_bound(notes.begin(),notes.end(),t)-notes.begin();return std::array<double,3>{60,62,64}[static_cast<size_t>(k%3)];},20);
    const auto followed=Player(Json::array({block(C,Major,3,Above)})).play(phrase);
    std::cout<<"HARMONIZER phrase of "<<notes.size()<<" notes: steepest step "<<steepest(followed)<<", of the notes "<<steepest(phrase)<<"\n";
    check(steepest(followed)<1.6f*steepest(phrase)*1.26f,"no step through a phrase");
    // In C major E takes a minor third and F a major one: past halfway to F, the voice would jump by a semitone.
    const auto swayed=Player(Json::array({block(C,Major,3,Above)})).play(bent([](double t) {return 64+.6*std::sin(2*Pi*5*t);},2));
    double lowest=200,highest=0;for(size_t end=24000;end<=swayed.size();end+=240) {const double note=noteAt(swayed,end,Rate);check(note>0,"the voice goes on");lowest=std::min(lowest,note);highest=std::max(highest,note);}
    std::cout<<"HARMONIZER vibrato of .6 semitone on E: the voice from "<<lowest<<" to "<<highest<<"\n";
    check(lowest>66.3 && highest<67.7,"the interval holds through the vibrato");
}
void aNoteUnderTheLowestGetsNoVoice() {
    std::cout<<"TEST a note under the lowest note harmonized gets no voice, and one from it up does\n";
    constexpr int A2=45;
    // In E minor a third above: A takes a minor third, C a major one.
    for(const auto& [played,expected]:{std::pair{40,0},{43,0},{45,48},{48,52}}) {
        const auto in=string(played,2);
        const auto out=Player(Json::array({node(with(settings(E,Minor,3,Above),"harmonizer.lowest.note",A2))})).play(in);
        const std::vector<float> late(out.begin()+48000,out.end()),heard(in.begin()+48000,in.end());
        const double level=20*std::log10(std::max(rms(late),1e-12)/rms(heard));
        std::cout<<"HARMONIZER lowest A2, note "<<played<<": "<<level<<" dB, loudest "<<loudest(out,played).first<<"\n";
        if(expected!=0)check(std::abs(level)<3 && loudest(out,played).first==expected,"the voice from the lowest note up");
        else check(level<-60,"no voice under the lowest note, the mix at 100 % leaving nothing");
    }
    const auto in=string(40,2);const auto plain=Player(Json::array()).play(in);
    const auto out=Player(Json::array({node(with(settings(E,Minor,3,Above,50),"harmonizer.lowest.note",A2))})).play(in);
    float worst=0;for(size_t i=24000;i<in.size();++i)worst=std::max(worst,std::abs(out[i]-plain[i-768]));
    std::cout<<"HARMONIZER lowest A2, low E at 50 %: largest difference from the original "<<worst<<"\n";check(worst<1e-6f,"under the lowest note, the original alone at the level of the mix");
}
void justIntervalsTakeTheirPureRatios() {
    std::cout<<"TEST checked, each interval takes its pure ratio; unchecked, the equal temperament's\n";
    // Each interval of the four scales, by its number and its width in semitones, and its ratio.
    struct Row {int interval,semitones;double ratio;};
    const std::vector<Row> rows{{3,3,6./5},{3,4,5./4},{4,4,32./25},{4,5,4./3},{4,6,45./32},{5,6,64./45},{5,7,3./2},{5,8,25./16},{6,8,8./5},{6,9,5./3}};
    for(const auto& row:rows)for(const int sign:{1,-1}) {
        const double expected=sign*1200*std::log2(row.ratio)/100;
        check(std::abs(namplivi::harmonizerJustSemitones(row.interval,sign*row.semitones)-expected)<1e-9,"the pure ratio of the interval");
    }
    // A width no scale gives an interval keeps the equal temperament's.
    check(namplivi::harmonizerJustSemitones(3,5)==5,"an interval without a ratio");
    struct Case {const char* what;int tonic,scale,interval,direction,played,semitones;double ratio;};
    for(const auto& c:std::vector<Case>{
        {"E minor, third above E: a minor third",E,Minor,3,Above,64,3,6./5},{"C major, third above C: a major third",C,Major,3,Above,60,4,5./4},
        {"C major, third below E: a major third under",C,Major,3,Below,64,-4,5./4},{"E minor, fifth above E: a fifth",E,Minor,5,Above,64,7,3./2},
        {"C major, sixth above C: a major sixth",C,Major,6,Above,60,9,5./3},{"C major, fourth above F: an augmented fourth",C,Major,4,Above,65,6,45./32},
        {"A harmonic minor, fourth above G sharp: a diminished fourth",9,HarmonicMinor,4,Above,68,4,32./25}}) {
        const auto off=[&](bool just) {
            const auto out=Player(Json::array({node(with(settings(c.tonic,c.scale,c.interval,c.direction),"harmonizer.just",just))})).play(string(c.played,2));
            const std::vector<float> late(out.begin()+48000,out.end());const double equal=hertz(c.played+c.semitones);
            double cents=0,most=0;for(double at=-30;at<=30;at+=.25) {const double level=tone(late,equal*std::pow(2.,at/1200));if(level>most) {most=level;cents=at;}}
            return cents;
        };
        const double pure=(c.semitones>0 ? 1 : -1)*1200*std::log2(c.ratio)-100*c.semitones,heard=off(true),tempered=off(false);
        std::cout<<"HARMONIZER just "<<c.what<<": "<<heard<<" cents from the tempered note, the ratio "<<pure<<"; unchecked "<<tempered<<"\n";
        check(std::abs(heard-pure)<1 && std::abs(tempered)<1,c.what);
    }
}
void theNotesFollowTheReferencePitch() {
    std::cout<<"TEST a guitar tuned to another A gets the voice of its notes once the reference pitch is set to it\n";
    // E minor, a third above: E gets G, three semitones up, and D sharp, outside the scale, F sharp, four.
    const auto voiceOff=[](double reference,double tunedTo) {
        const double played=tunedTo*std::pow(2.,(64-69)/12.);
        auto in=bent([&](double) {return 69+12*std::log2(played/440);},2);
        const auto out=Player(Json::array({node(with(settings(E,Minor,3,Above),"harmonizer.reference.hz",reference))})).play(in);
        const std::vector<float> late(out.begin()+48000,out.end());
        double semitones=0,most=0;for(double at=200;at<=500;at+=1) {const double level=tone(late,played*std::pow(2.,at/1200));if(level>most) {most=level;semitones=at/100;}}
        return semitones;
    };
    for(const double tuning:{415.,432.,440.}) {
        const double tuned=voiceOff(tuning,tuning);
        std::cout<<"HARMONIZER reference "<<tuning<<" Hz, guitar tuned to it: the voice "<<tuned<<" semitones above E\n";
        check(std::abs(tuned-3)<.03,"a third above E, tuned alike");
    }
    const double untold=voiceOff(440,415);
    std::cout<<"HARMONIZER reference 440 Hz, guitar tuned to 415 Hz: the voice "<<untold<<" semitones above its E\n";
    check(std::abs(untold-4)<.03,"heard as D sharp at 440 Hz");
}
void theNoteItRecognizesIsTold() {
    std::cout<<"TEST the engine tells the note a harmonizer recognizes, at its reference pitch, none in a silence or for another block\n";
    const auto heard=[](Player& player) {int32_t note=0;ok(namplivi_harmonizer_note(player.e.h,"voice",5,&note));return note;};
    Player player(Json::array({block(E,Minor,3,Above)}));
    check(heard(player)==-1,"none before a note");
    player.play(string(45,1));check(heard(player)==45,"the A played");
    player.play(std::vector<float>(48000,0));check(heard(player)==-1,"none once it has faded");
    // A guitar tuned to 415 Hz plays its A at 415 Hz: at 440 Hz it is a G sharp.
    Player tuned(Json::array({node(with(settings(E,Minor,3,Above),"harmonizer.reference.hz",415))}));
    tuned.play(bent([](double) {return 57+12*std::log2(415./440);},1));check(heard(tuned)==57,"the note at the block's reference pitch");
    Player other(Json::array({pitchtest::block(0,30,100,"voice")}));int32_t note=0;
    check(namplivi_harmonizer_note(other.e.h,"voice",5,&note)==NAMPLIVI_ERROR && namplivi_harmonizer_note(other.e.h,"none",4,&note)==NAMPLIVI_ERROR,"no note for another block");
}
void itsCostIsListed() {
    std::cout<<"TEST the harmonizer has its line among the blocks' costs\n";
    Player player(Json::array({block(E,Minor,3,Above)}));player.play(string(40,2));const auto costs=blockCosts(player.e.h);
    std::cout<<"HARMONIZER cost "<<costs.dump()<<"\n";check(costs.size()==1 && costs[0]["id"]=="voice" && costs[0]["share"].get<double>()>0,"its cost");
}
void aSettingMissingOrOutOfRangeIsRefused() {
    std::cout<<"TEST a setting missing or out of range is refused\n";
    const auto refused=[](const Json& parameters) {Handle h;ok(namplivi_offline(h.h,Rate,128));ok(namplivi_cancel(h.h,1));return submit(h.h,Json::array({node(parameters)}),1)==NAMPLIVI_ERROR;};
    check(!refused(settings(11,3,6,1,0)),"the bounds are accepted");
    for(const Json& wrong:{settings(12,0,3,0),settings(-1,0,3,0),settings(0,4,3,0),settings(0,0,2,0),settings(0,0,7,0),settings(0,0,3,2),settings(0,0,3,0,101),Json{{"harmonizer.tonic",0}}})check(refused(wrong),"refused");
    auto half=settings(0,0,3,0);half["harmonizer.tonic"]=.5;check(refused(half),"a tonic between two notes");
    check(!refused(with(settings(0,0,3,0),"harmonizer.lowest.note",88)),"the highest lowest note is accepted");
    for(const double lowest:{31.,89.,40.5})check(refused(with(settings(0,0,3,0),"harmonizer.lowest.note",lowest)),"a lowest note out of range refused");
    for(const double just:{-1.,2.,.5})check(refused(with(settings(0,0,3,0),"harmonizer.just",just)),"just intervals neither checked nor unchecked refused");
    for(const double reference:{392.,494.,432.5})check(!refused(with(settings(0,0,3,0),"harmonizer.reference.hz",reference)),"a reference within its bounds accepted");
    for(const double reference:{391.9,494.1})check(refused(with(settings(0,0,3,0),"harmonizer.reference.hz",reference)),"a reference out of range refused");
}
#ifdef NAMPLIVI_GUITAR_RECORDINGS
// The first number between <tag> and </tag>.
double annotated(const std::filesystem::path& path,const std::string& tag) {
    std::ifstream file(path);const std::string text((std::istreambuf_iterator<char>(file)),{});
    const auto at=text.find("<"+tag+">");check(at!=std::string::npos,"an annotation");return std::stod(text.substr(at+tag.size()+2));
}
void theVoiceFollowsRecordedNotes() {
    std::cout<<"TEST on 48 recorded guitar notes the voice is the note expected, from soon after the attack\n";
    std::vector<std::filesystem::path> files;
    for(const auto& entry:std::filesystem::recursive_directory_iterator(NAMPLIVI_GUITAR_RECORDINGS))if(entry.path().extension()==".wav")files.push_back(entry.path());
    std::sort(files.begin(),files.end());check(files.size()==48,"the 48 notes");
    double latest=0,longestWrong=0,longestGap=0;
    for(const auto& path:files) {
        const auto in=normalizationtest::recordedNote(path);auto xml=path;xml.replace_extension(".xml");
        const int played=static_cast<int>(annotated(xml,"pitch"));const double onset=annotated(xml,"onsetSec")*1000;
        // The tonic is the note itself, so that each gets a minor third.
        Player player(Json::array({block(played%12,Minor,3,Above)}),44100);const auto out=player.play(in);
        double right=-1,wrong=0,gap=0;
        for(size_t end=1764;end<=out.size();end+=44) {
            const double ms=double(end)/44.1-onset;if(ms<0 || ms>800)continue;
            const double note=noteAt(out,end,44100);const bool good=note>0 && std::lround(note)==played+3;
            if(good && right<0)right=ms;
            if(right>=0 && !good)gap+=1;
            if(note>0 && !good)wrong+=1;
        }
        std::cout<<"HARMONIZER recorded "<<played<<": the voice at "<<right<<" ms, another note for "<<wrong<<" ms, away for "<<gap<<" ms\n";
        check(right>=0,"the note expected");latest=std::max(latest,right);longestWrong=std::max(longestWrong,wrong);longestGap=std::max(longestGap,gap);
    }
    std::cout<<"HARMONIZER recorded, at worst: the voice at "<<latest<<" ms, another note for "<<longestWrong<<" ms, away for "<<longestGap<<" ms\n";
    // Finding the lowest note, the delay of the block, and the 40 ms of the voice the measure needs to name it.
    check(latest<90 && longestWrong<=10 && longestGap<=10,"soon, and without a hole");
}
#endif
}
void harmonizerTests() {
    using namespace harmonizertest;
    theIntervalFollowsTheScale();theVoiceIsTheNoteExpected();theMixGoesFromTheOriginalToTheVoice();withoutANoteOnlyTheOriginalIsHeard();
    theVoiceComesAtTheDeclaredDelay();theIntervalChangesWithTheNoteAndNotWithAVibrato();aNoteUnderTheLowestGetsNoVoice();justIntervalsTakeTheirPureRatios();theNotesFollowTheReferencePitch();theNoteItRecognizesIsTold();itsCostIsListed();aSettingMissingOrOutOfRangeIsRefused();
#ifdef NAMPLIVI_GUITAR_RECORDINGS
    theVoiceFollowsRecordedNotes();
#endif
    std::cout<<"PASS harmonizer: the scale's intervals, the mix, the delay, the changes of note\n";
}
