// The test sound on the test device that stands for a driver: which output it comes out of, when, and
// what stops it.
struct Outputs { std::vector<float> left,right; };
Outputs deviceOutputs(uint64_t handle,size_t frames) {
    Outputs out;std::vector<float> in(128),l(128),r(128);
    while(out.left.size()<frames) {
        ok(namplivi_test_device_render(handle,in.data(),l.data(),r.data(),128,2));
        out.left.insert(out.left.end(),l.begin(),l.end());out.right.insert(out.right.end(),r.begin(),r.end());
    }
    return out;
}
// An empty chain that plays on silence: nothing but the test sound comes out.
void silentDevice(uint64_t handle,double rate) {
    ok(namplivi_test_device_open(handle,rate,128));
    ok(namplivi_suspend(handle,1));load(handle,Json::array(),1);
    for(int i=0;i<64 && poll(handle).appliedRevision!=1;++i)deviceOutputs(handle,128);
    ok(namplivi_mute(handle,0));
    check(silent(deviceOutputs(handle,4096).left),"silence before the test sound");
}
// The first and last frames that sound.
std::pair<size_t,size_t> sounding(const std::vector<float>& side) {
    auto heard=[](float f) {return std::abs(f)>1e-3f;};
    const auto first=std::find_if(side.begin(),side.end(),heard);
    const auto last=std::find_if(side.rbegin(),side.rend(),heard);
    return {static_cast<size_t>(first-side.begin()),static_cast<size_t>(side.rend()-last)};
}
void testSoundTests() {
    std::cout<<"TEST the test sound plays on the left, then on the right\n";
    Handle e;
    check(namplivi_sound_test(e.h)==NAMPLIVI_ERROR,"without a device, no test sound");
    for(const double rate:{48000.,44100.}) {
        silentDevice(e.h,rate);
        const auto before=levels(e.h);
        ok(namplivi_sound_test(e.h));
        const auto [left,right]=deviceOutputs(e.h,static_cast<size_t>(rate*2));
        const auto [leftFrom,leftTo]=sounding(left);const auto [rightFrom,rightTo]=sounding(right);
        check(leftFrom<128 && leftTo>leftFrom,"the left side sounds at once");
        check(rightFrom>leftTo+static_cast<size_t>(rate*.2) && rightTo<right.size(),"then the right one alone, after a silence, and it ends");
        check(leftTo-leftFrom==rightTo-rightFrom,"the same sound on both");
        check(std::equal(left.begin()+leftFrom,left.begin()+leftTo,right.begin()+rightFrom),"sample for sample");
        const float peak=peakOf(left.begin(),left.end());
        check(peak>.12f && peak<.25f,"clearly heard, well under the maximum");
        float step=0;for(size_t i=1;i<left.size();++i)step=std::max(step,std::abs(left[i]-left[i-1]));
        check(step<.0235f,"no click at its ends");
        const auto after=levels(e.h);
        check(after.outputClipped==before.outputClipped && after.inputClipped==before.inputClipped,"it is no clipping");
        check(silent(deviceOutputs(e.h,48000).left),"once only");
        ok(namplivi_stop(e.h));
    }
    std::cout<<"TEST the emergency mute ends the test sound\n";
    silentDevice(e.h,48000);
    ok(namplivi_sound_test(e.h));
    check(!silent(deviceOutputs(e.h,4096).left),"it plays");
    ok(namplivi_mute(e.h,1));
    auto muted=deviceOutputs(e.h,256);check(silent(muted.left) && silent(muted.right),"cut at the next buffer");
    ok(namplivi_mute(e.h,0));
    auto lifted=deviceOutputs(e.h,96000);check(silent(lifted.left) && silent(lifted.right),"lifted, the rest is not heard");
    check(poll(e.h).rtAllocations==0,"no allocation");
    ok(namplivi_stop(e.h));
    std::cout<<"TEST the test sound alone, in place of the chain, on a device just opened\n";
    {
        uint32_t playing=1;
        check(namplivi_sound_test_alone(e.h)==NAMPLIVI_ERROR,"without a device, no test sound alone");
        check(namplivi_sound_test_playing(e.h,nullptr)==NAMPLIVI_ERROR,"its state needs somewhere to go");
        // A chain that plays the input, a steady tone, never let in: the device as an open leaves it.
        ok(namplivi_test_device_open(e.h,48000,128));
        ok(namplivi_suspend(e.h,1));load(e.h,Json::array(),1);
        std::vector<float> tone(128,.3f),l(128),r(128);
        for(int i=0;i<64 && poll(e.h).appliedRevision!=1;++i)ok(namplivi_test_device_render(e.h,tone.data(),l.data(),r.data(),128,2));
        check(poll(e.h).muted,"the output starts cut");
        ok(namplivi_sound_test_playing(e.h,&playing));check(playing==0,"nothing plays before it is asked for");
        ok(namplivi_sound_test_alone(e.h));
        ok(namplivi_sound_test_playing(e.h,&playing));check(playing==1,"asked, it plays");
        Outputs out;
        while(out.left.size()<96000) {
            ok(namplivi_test_device_render(e.h,tone.data(),l.data(),r.data(),128,2));
            out.left.insert(out.left.end(),l.begin(),l.end());out.right.insert(out.right.end(),r.begin(),r.end());
        }
        const auto [leftFrom,leftTo]=sounding(out.left);const auto [rightFrom,rightTo]=sounding(out.right);
        check(leftFrom<128 && rightFrom>leftTo && rightTo<out.right.size(),"on the left, then on the right, and it ends");
        const float peak=peakOf(out.left.begin(),out.left.end());
        check(peak>.17f && peak<.19f,"at its own level, the chain's tone not in it");
        // Below what `sounding` hears: the beeps' ramps end under it, where the chain's tone is .3.
        check(peakOf(out.left.begin()+leftTo,out.left.begin()+rightFrom)<1e-3f,"the chain silent between the two");
        check(peakOf(out.right.begin()+rightTo,out.right.end())<1e-3f && peakOf(out.left.begin()+rightFrom,out.left.end())<1e-3f,"and after");
        ok(namplivi_sound_test_playing(e.h,&playing));check(playing==0,"over once it has ended");
        ok(namplivi_sound_test_alone(e.h));
        ok(namplivi_test_device_render(e.h,tone.data(),l.data(),r.data(),128,2));check(!silent(l),"asked again, it plays");
        ok(namplivi_mute(e.h,1));
        ok(namplivi_test_device_render(e.h,tone.data(),l.data(),r.data(),128,2));check(silent(l) && silent(r),"the emergency mute cuts it");
        ok(namplivi_sound_test_playing(e.h,&playing));check(playing==0,"and ends it");
        check(poll(e.h).rtAllocations==0,"no allocation alone");
        ok(namplivi_stop(e.h));
    }
    std::cout<<"TEST the test sound alone plays wherever the device's callbacks fall while it is asked for\n";
    {
        ok(namplivi_test_device_open(e.h,48000,128));
        ok(namplivi_suspend(e.h,1));load(e.h,Json::array(),1);
        std::atomic<bool> over{false},failed{false};std::atomic<uint64_t> callbacks{0};
        std::thread driver([&] {
            std::vector<float> in(1),l(1),r(1);
            while(!over) {if(namplivi_test_device_render(e.h,in.data(),l.data(),r.data(),1,2)!=NAMPLIVI_OK)failed=true;++callbacks;}
        });
        // Past a callback begun after now: what was asked before is taken.
        const auto taken=[&] {for(const auto from=callbacks.load();callbacks<from+3 && !failed;)std::this_thread::yield();};
        int lost=0;
        for(int i=0;i<200000 && !failed;++i) {
            ok(namplivi_mute(e.h,1));taken(); // As an open leaves the output, no sound under way.
            ok(namplivi_sound_test_alone(e.h));taken();
            uint32_t playing=0;ok(namplivi_sound_test_playing(e.h,&playing));lost+=playing==0;
        }
        over=true;driver.join();
        check(!failed,"the callbacks");check(lost==0,"every one asked for plays");
        ok(namplivi_stop(e.h));
    }
    std::cout<<"PASS the test sound\n";
}
