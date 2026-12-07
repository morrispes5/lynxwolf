import math, wave, struct
from pathlib import Path
p=Path(__file__).with_name('lynxwolf-clear-sting.wav')
sr=22050; notes=[(74,0),(81,.24),(86,.48),(90,.72),(86,1.0),(93,1.3),(98,1.65),(105,2.05)]
dur=2.8; n=int(sr*dur); x=[]
for i in range(n):
 t=i/sr; v=0
 for midi,on in notes:
  dt=t-on
  if 0<=dt<.65:
   f=440*2**((midi-69)/12); env=min(1,dt*80)*math.exp(-dt*5.5)
   v+=.28*env*(math.sin(2*math.pi*f*dt)+.22*math.sin(2*math.pi*f*2.01*dt))
 x.append(max(-1,min(1,v)))
with wave.open(str(p),'wb') as w:
 w.setnchannels(1);w.setsampwidth(2);w.setframerate(sr);w.writeframes(b''.join(struct.pack('<h',int(v*0.6*32767)) for v in x))
print(p.name,p.stat().st_size,'bytes',dur,'seconds')
