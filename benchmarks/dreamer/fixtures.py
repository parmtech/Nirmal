"""Independent expected states for matched finite-inference workloads."""
import random

LOW,HIGH = -(2**31),2**31-1

def models():
    fixtures = {'single': (b'dream v0; remember v0 7;\n',b'7\n')}
    links = [f'together v{i+1} v{i} v63;' for i in range(60)]
    rng = random.Random(62274)
    for shape,ordered in (
        ('forward',links),('reverse',links[::-1]),
        ('shuffled',rng.sample(links,len(links))),
        ('repeated',links[:10]*5+links[::-1]),
    ):
        for count in (60,450):
            records = [f'dream v60; remember v0 {x}; remember v63 1;'+''.join(ordered)
                       for x in range(count)]
            want = [str(x+60) for x in range(count)]
            fixtures[f'{shape}-{count}'] = lines(records,want)
    records,want = [],[]
    for i in range(450):
        pick = i % 5
        if pick==0:
            root = f'either v0 {i} {i+1}; remember v63 1;'
            expected = '!4'
        elif pick==1:
            root = f'either v0 {HIGH} {i}; remember v63 1;'
            expected = str(i+60)
        elif pick==2:
            root = f'remember v0 {LOW}; remember v63 -1;'
            expected = '!3'
        elif pick==3:
            root = f'either v0 {i} {i}; remember v63 1;'
            expected = str(i+60)
        else:
            root = 'remember v63 1;'
            expected = '!4'
        records.append('dream v60;'+root+''.join(links[::-1]))
        want.append(expected)
    fixtures['choices-450'] = lines(records,want)
    records = [f'dream v2; remember v0 {800000000+i}; remember v1 900000000; together v2 v0 v1;'
               for i in range(8000)]
    fixtures['steady-8000'] = lines(records,[str(1700000000+i) for i in range(8000)])
    return fixtures

def lines(records,want):
    source = ('\n'.join(records)+'\n').encode()
    expected = ('\n'.join(want)+'\n').encode()
    assert len(source)<=1048576
    return source,expected


def packed_models():
    """Generate checked packed-chain inputs and expected little-endian output."""
    from struct import pack

    rng = random.Random(71207)
    signed_edges = (LOW, LOW + 1, -1, 0, 1, HIGH - 1, HIGH)
    pairs = [(a, b) for a in signed_edges for b in signed_edges]
    pairs.extend((rng.randrange(LOW, HIGH + 1), rng.randrange(-1000000, 1000001))
                 for _ in range(24000 - len(pairs)))
    for count in (1, 24000, 120000):
        payload = bytearray(b'DRMF\x01\x02\x00\x00')
        expected = bytearray(b'DRMR\x01\x02\x00\x00')
        for i in range(count):
            a, b = pairs[i % len(pairs)]
            payload.extend(pack('<ii', a, b))
            result = a + 60 * b
            expected.extend(pack('<ii', result, 0) if LOW <= result <= HIGH else pack('<ii', 0, 3))
        yield f'packed-{count}', bytes(payload), bytes(expected)

def shared_models():
    """Generate five-field rows with valid, conflicting and ambiguous answers."""
    rng = random.Random(64219)
    rows, expected = [], []
    for i in range(24000):
        total, a, b = (rng.randrange(LOW, HIGH + 1) for _ in range(3))
        lock = int(i % 5 != 0)
        fixed = (a, b, 0)[i % 3]
        rows.append(f'{total} {a} {b} {lock} {fixed}')
        results = {
            total - x for x in (a, b)
            if (not lock or x == fixed) and LOW <= total - x <= HIGH
        }
        expected.append('!3' if not results else '!4' if len(results) > 1 else str(results.pop()))
    for n in (1, 500, 8000, 24000):
        name = f'shared-{n}'
        payload, oracle = lines(rows[:n], expected[:n])
        yield name, payload, oracle
