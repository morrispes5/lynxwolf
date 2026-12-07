import math, wave, struct
from pathlib import Path

out=Path(r'C:\Users\USER\Documents\Codex\2026-12-06\dongdong\outputs\lynxwolf-assets\audio\lynxwolf-main-theme.wav')
sr=44100; bpm=112; beat=60/bpm; bar=4*beat; bars=16; duration=bar*bars
# Original synthesized composition: D minor with cheeky chromatic wolf-like motif.
# Each bar's notes (MIDI pitch, beat offset, duration beats, amplitude, timbre).
melody=[(74,0,.38,.23,'bell'),(77,.5,.32,.19,'bell'),(81,1,.55,.23,'bell'),(79,1.75,.25,.14,'pluck'),(74,2,.35,.20,'bell'),(72,2.5,.35,.18,'pluck'),(69,3,.75,.22,'bell'),
(74,0,.35,.2,'bell'),(77,.5,.35,.17,'pluck'),(84,1,.55,.24,'bell'),(81,1.75,.25,.15,'pluck'),(79,2,.45,.2,'bell'),(77,2.75,.3,.16,'pluck'),(74,3.25,.5,.2,'bell'),
(72,0,.35,.2,'bell'),(76,.5,.35,.18,'pluck'),(79,1,.55,.24,'bell'),(77,1.75,.25,.15,'pluck'),(72,2,.35,.2,'bell'),(74,2.5,.35,.18,'pluck'),(76,3,.75,.22,'bell'),
(69,0,.4,.19,'bell'),(72,.5,.35,.18,'pluck'),(77,1,.55,.23,'bell'),(76,1.75,.25,.14,'pluck'),(74,2,.35,.2,'bell'),(72,2.5,.35,.17,'pluck'),(69,3,.75,.23,'bell')]
# wrap melody into four-bar phrase
bass=[(38,0,1.5),(45,2,1),(41,0,1.5),(48,2,1),(36,0,1.5),(43,2,1),(33,0,1.5),(40,2,1)]
N=int(duration*sr); samples=[]
for i in range(N):
 t=i/sr; bpos=(t%bar)/beat; bar_idx=int(t/bar); phrasebar=bar_idx%4
 v=0.0
 # low pulsing bass, syncopated at beats 1 and 3
 for pitch,off,dur in bass[bar_idx%8:bar_idx%8+1]:
  for onset in [0,2]:
   dt=(t%bar)-onset*beat
   if 0<=dt<1.5*beat:
    f=440*2**((pitch-69)/12); env=min(1,dt*45)*math.exp(-dt*2.0)
    v += .20*env*math.sin(2*math.pi*f*dt)
 # melody notes with attacks and decays; four-bar loop repeats
 local=t%(bar*4)
 for p,o,d,a,kind in melody:
  start=(int(local/bar)*bar)+(o*beat)
  if start<=local<start+d*beat:
   dt=local-start; f=440*2**((p-69)/12); env=min(1,dt*60)*math.exp(-dt*(3.2 if kind=='bell' else 5.0))
   tone=math.sin(2*math.pi*f*dt)
   tone += (.28*math.sin(2*math.pi*f*2.01*dt) if kind=='bell' else .12*math.sin(2*math.pi*f*3*dt))
   v+=a*env*tone
 # faint nocturnal pad: soft fifths, ducked to avoid masking melody
 f1=440*2**((50-69)/12); f2=440*2**((57-69)/12)
 v+=.035*(math.sin(2*math.pi*f1*t)+.6*math.sin(2*math.pi*f2*t))*(.8+.2*math.sin(2*math.pi*.12*t))
 # subtle tick percussion on offbeats
 phase=(t%beat)/beat
 if abs(phase-.5)<.025 or abs(phase)<.018:
  v += .045*math.sin(2*math.pi*1900*t)*max(0,1-abs(phase-.5)*30)
 # equal-power stereo width from a restrained stereo delay proxy
 samples.append(max(-1,min(1,v)))
with wave.open(str(out),'wb') as w:
 w.setnchannels(1); w.setsampwidth(2); w.setframerate(sr); w.writeframes(b''.join(struct.pack('<h',int(x*0.62*32767)) for x in samples))
print(f'{out} {out.stat().st_size} bytes {duration:.2f}s mono PCM16 {sr}Hz')
