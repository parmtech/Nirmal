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
