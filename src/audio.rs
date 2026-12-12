// Short, generated PCM cues. The buffers stay alive while Windows plays them.
#[cfg(windows)]
use std::sync::OnceLock;
#[cfg(windows)]
#[link(name="winmm")]
extern "system" {fn PlaySoundA(data:*const u8,module:usize,flags:u32)->i32;}
#[cfg(windows)]
fn wave(idx:usize)->Vec<u8>{
 let (freq,secs,glide,noise)=[(700.,0.09,1.3,0.01),(195.,0.136,-0.62,0.42),(138.,0.23,-0.67,0.65),(570.,0.24,-0.84,0.14),(495.,0.16,0.5,0.02),(884.,0.38,0.68,0.0),(220.,0.42,-0.6,0.1)][idx];
 let count=(secs*22050.)as u32;
 let mut out=Vec::new();
 out.extend(b"RIFF");out.extend((36+2*count).to_le_bytes());out.extend(b"WAVEfmt ");
 for val in [16u32,65537,22050,44100,1048578]{out.extend(val.to_le_bytes())}
 out.extend(b"data");out.extend((2*count).to_le_bytes());
 let mut seed=11u32;let mut phase=0f32;
 for n in 0..count{
 seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
 let f=n as f32/count as f32;phase+=std::f32::consts::TAU*freq*(1.+f*glide)/22050.;
 let amp=(1.-f).powi(3)*(f*48.).min(1.)*6500.;
 let v=(phase.sin()*(1.-noise)+(seed as i32 as f32/2147483648.)*noise)*amp;
 out.extend((v as i16).to_le_bytes())
 }out
}
pub fn cue(idx:usize){
 #[cfg(windows)]{
 static SAMPLES:OnceLock<Vec<Vec<u8>>>=OnceLock::new();
 let sample=&SAMPLES.get_or_init(||(0..7).map(wave).collect())[idx];
 // SND_ASYNC | SND_NODEFAULT | SND_MEMORY. SAMPLES is immutable static storage.
 unsafe{PlaySoundA(sample.as_ptr(),0,7);}
 }
}
