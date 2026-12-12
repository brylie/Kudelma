"""Closed-form responses for the bell near half the sample rate (#560), in f64.

Run: python3 -I docs/research/2026-12-12-spike-recovery-and-bell.py

Compares today's bilinear bell, the same at twice the rate, Vicanek's matched
bell, and Orfanidis's prescribed-Nyquist-gain bell, against the analogue bell
H(s) = (s^2 + s sqrt(G)/Q + 1) / (s^2 + s / (sqrt(G) Q) + 1), with s normalised
to the centre. The formulas are those of M. Vicanek, "Matched Second Order
Digital Filters", 2016: eqs. 11, 12, 25 to 29, and 42 to 45 for the matched bell,
and eqs. 13 to 18 for Orfanidis's design as that paper gives it. The measured
tables of the snapshot come from crates/loom-modules/tests/matched_bell.rs,
which runs the real f32 filter; this script gives the Orfanidis column, which
the Rust code does not build.
"""
import cmath, math

def analog_db(f, f0, gdb, q):
    G = 10**(gdb/20); w = f/f0; s = 1j*w
    return 20*math.log10(abs((s*s + s*math.sqrt(G)/q + 1)/(s*s + s/(math.sqrt(G)*q) + 1)))

def biquad_db(b, a, f, fs):
    z = cmath.exp(-1j*2*math.pi*f/fs)
    return 20*math.log10(abs((b[0]+b[1]*z+b[2]*z*z)/(1+a[0]*z+a[1]*z*z)))

def blt(f0, gdb, q, fs):
    # Our SVF bell: prewarp centre, damping 1/(q a), mix. Equivalent biquad from bilinear of the prototype.
    G = 10**(gdb/20); g = math.tan(math.pi*f0/fs)
    kn = math.sqrt(G)/q; kd = 1/(math.sqrt(G)*q)
    D = 1 + g*kd + g*g
    b = [(1 + g*kn + g*g)/D, 2*(g*g-1)/D, (1 - g*kn + g*g)/D]
    a = [2*(g*g-1)/D, (1 - g*kd + g*g)/D]
    return b, a

def matched(f0, gdb, q, fs):
    # Vicanek 2016, eqs. 11, 12, 25-27, 29, 42-45. zeta = 1/(2 Qpole), Qpole = sqrt(G) q.
    G = 10**(gdb/20); w0 = 2*math.pi*f0/fs
    zeta = 1/(2*math.sqrt(G)*q)
    if zeta <= 1:
        a1 = -2*math.exp(-zeta*w0)*math.cos(math.sqrt(1-zeta*zeta)*w0)
    else:
        a1 = -2*math.exp(-zeta*w0)*math.cosh(math.sqrt(zeta*zeta-1)*w0)
    a2 = math.exp(-2*zeta*w0)
    A0 = (1+a1+a2)**2; A1 = (1-a1+a2)**2; A2 = -4*a2
    p1 = math.sin(w0/2)**2; p0 = 1-p1; p2 = 4*p0*p1
    B0 = A0
    R1 = (A0*p0 + A1*p1 + A2*p2)*G*G
    R2 = (-A0 + A1 + 4*(p0-p1)*A2)*G*G
    B2 = (R1 - R2*p1 - B0)/(4*p1*p1)
    B1 = R2 + B0 + 4*(p1-p0)*B2
    W = 0.5*(math.sqrt(B0) + math.sqrt(B1))
    b0 = 0.5*(W + math.sqrt(W*W + B2))
    b1 = 0.5*(math.sqrt(B0) - math.sqrt(B1))
    b2 = -B2/(4*b0)
    return [b0, b1, b2], [a1, a2]

def orfanidis(f0, gdb, q, fs):
    # Orfanidis 1997 as summarised by Vicanek 2016 eqs. 13-18: G0 = 1, G1 = analogue gain at Nyquist,
    # bandwidth w0/Q, GB = sqrt(G).
    G = 10**(gdb/20); G0 = 1.0
    G1 = 10**(analog_db(fs/2, f0, gdb, q)/20)
    GB = math.sqrt(G)
    w0 = 2*math.pi*f0/fs; dw = w0/q
    try:
        W0 = math.tan(w0/2)
        dW = (1 + math.sqrt((GB**2-G0**2)/(GB**2-G1**2))*math.sqrt((G**2-G1**2)/(G**2-G0**2))*W0**2) * math.tan(dw/2)
        W2 = math.sqrt((G**2-G1**2)/(G**2-G0**2))*W0**2
        C = dW**2*abs(GB**2-G1**2) - 2*W2*(abs(GB**2-G0*G1) - math.sqrt((GB**2-G0**2)*(GB**2-G1**2)))
        D = 2*W2*(abs(G**2-G0*G1) - math.sqrt((G**2-G0**2)*(G**2-G1**2)))
        A = math.sqrt((C+D)/abs(G**2-GB**2)); B = math.sqrt((G**2*C + GB**2*D)/abs(G**2-GB**2))
    except (ValueError, ZeroDivisionError):
        return None
    den = 1 + W2 + A
    b = [(G1 + G0*W2 + B)/den, -2*(G1 - G0*W2)/den, (G1 + G0*W2 - B)/den]
    a = [-2*(1-W2)/den, (1 + W2 - A)/den]
    return b, a

def svf_of(b, a):
    """g, k and the mix (dry, band, low) that realise biquad b/a on the trapezoidal SVF:
    y = cH*x + (cB - cH*k)*BP + (cL - cH)*LP, since HP = x - k*BP - LP."""
    a1, a2 = a
    g = math.sqrt((1+a1+a2)/(1-a1+a2)); k = 2*(1-a2)/((1-a1+a2)*g)
    cL = sum(b[i]*(1,1,1)[i] for i in range(3))/(1+a1+a2)
    cH = (b[0]-b[1]+b[2])/(1-a1+a2)
    cB = 2*(b[0]-b[2])/(g*(1-a1+a2))
    return g, k, (cH, cB - cH*k, cL - cH)

def report():
    freqs = [1000, 2000, 4000, 8000, 12000, 16000, 18000, 20000]
    print("Bell +12 dB Q 1 at 16 kHz: dB at 8k/16k/20k, and max |error| 20 Hz-20 kHz vs analogue")
    for fs in (44100, 48000, 96000):
        rows = {"analogue": None, "today (BLT)": blt(16000, 12, 1, fs), "today at 2x": blt(16000, 12, 1, 2*fs),
                "Vicanek matched": matched(16000, 12, 1, fs), "Orfanidis": orfanidis(16000, 12, 1, fs)}
        for name, biquad in rows.items():
            rate = 2*fs if "2x" in name else fs
            if name == "analogue":
                v = [analog_db(f, 16000, 12, 1) for f in (8000, 16000, 20000)]; err = 0
            elif biquad is None:
                print(f"  {fs} {name:16s} no solution"); continue
            else:
                v = [biquad_db(*biquad, f, rate) for f in (8000, 16000, 20000)]
                err = max(abs(biquad_db(*biquad, f, rate) - analog_db(f, 16000, 12, 1)) for f in [20*1.01**i for i in range(695)] if f <= 20000)
            print(f"  {fs} {name:16s} " + " ".join(f"{x:6.2f}" for x in v) + f"   max err {err:5.2f}")

if __name__ == "__main__":
    report()
    print()
    print("Max |error| vs analogue, 20 Hz to 20 kHz, fs 48 kHz")
    for f0, gdb, q in [(1000,12,1),(8000,12,1),(8000,-12,1),(16000,12,0.3),(16000,12,3),(16000,-24,1),(16000,24,10),(12000,12,0.1)]:
        out=[]
        for name,fn,rate in [("BLT",blt,48000),("BLT 2x",blt,96000),("matched",matched,48000),("Orfanidis",orfanidis,48000)]:
            biquad=fn(f0,gdb,q,rate)
            if biquad is None: out.append(f"{name} n/a"); continue
            e=max(abs(biquad_db(*biquad,f,rate)-analog_db(f,f0,gdb,q)) for f in [20*1.01**i for i in range(695)] if f<=20000)
            out.append(f"{name} {e:5.2f}")
        print(f"  {f0} Hz {gdb:+} dB Q {q}: "+", ".join(out))
    print()
    print("SVF mapping of the matched bell: g>0, k>0, and mix (dry, band, low)")
    for f0,gdb,q,fs in [(16000,12,1,44100),(40,12,1,96000),(16000,-24,0.1,44100),(20000,24,10,44100),(1000,0.0,1,48000)]:
        b,a=matched(f0,gdb,q,fs); print(f"  {f0} {gdb:+} Q{q} @{fs}: g={svf_of(b,a)[0]:.5g} k={svf_of(b,a)[1]:.5g} mix="+", ".join(f"{m:.5g}" for m in svf_of(b,a)[2]))
