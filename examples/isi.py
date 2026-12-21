"""Decode a synthetic two-tap baseband line; initial previous symbol is 0."""

def decode(y, h):
    states = {0: (0, ())}
    for sample in y:
        states = {
            bit: min((cost + (sample-h[0]*bit-h[1]*prev)**2, path+(bit,))
                     for prev, (cost,path) in states.items())
            for bit in (-1,1)
        }
    return min(states.values())

def reference(y,h):
    from itertools import product
    return min((sum((s-h[0]*b-h[1]*p)**2
                    for s,b,p in zip(y,path,(0,)+path)), path)
               for path in product((-1,1), repeat=len(y)))

if __name__ == "__main__":
    from itertools import product
    cases = 0
    for h in product(range(-2,3), repeat=2):
        for n in range(5):
            for y in product(range(-2,3), repeat=n):
                assert decode(y,h) == reference(y,h)
                cases += 1
    # Ground truth [+1,-1,+1]. Memory makes the middle observation positive.
    y,h = (1,1,-1), (1,2)
    assert decode(y,h) == (0,(1,-1,1))
    assert tuple(1 if s>=0 else -1 for s in y) != (1,-1,1)
    print(f"cases={cases}; fixture cost=0 path=[1, -1, 1]")
