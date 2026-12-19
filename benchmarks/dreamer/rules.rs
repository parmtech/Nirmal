use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};

const SLOTS: usize = 64;
const RULES: usize = 128;
const CHOICES: usize = 8;

type Facts = [Option<i32>; SLOTS];
type Rule = [usize; 3];

#[derive(Clone, Copy, PartialEq)]
enum Answer {
    Value(i32),
    Malformed,
    Conflict,
    Uncertain,
}
struct Model {
    goal: usize,
    rules: Vec<Rule>,
    choices: Vec<(usize, [i32; 2])>,
    head: [usize; SLOTS],
    next: [usize; RULES * 3 + 1],
}

fn bind(facts: &mut Facts, slot: usize, value: i32) -> Result<bool, ()> {
    match facts[slot] {
        Some(known) if known != value => Err(()),
        Some(_) => Ok(false),
        None => { facts[slot] = Some(value); Ok(true) }
    }
}

impl Model {
    fn settle(&self, facts: &mut Facts) -> Result<(), ()> {
        let mut queue: VecDeque<_> = (0..self.rules.len()).collect();
        let mut queued = [false; RULES];
        queued[..self.rules.len()].fill(true);
        while let Some(i) = queue.pop_front() {
            queued[i] = false;
            let [out,a,b] = self.rules[i];
            let (slot, value) = match (facts[out], facts[a], facts[b]) {
                (_, Some(x), Some(y)) => (out, x.checked_add(y)),
                (Some(x), Some(y), _) => (b, x.checked_sub(y)),
                (Some(x), _, Some(y)) => (a, x.checked_sub(y)),
                _ => continue,
            };
            if !bind(facts,slot,value.ok_or(())?)? { continue; }
            let mut edge = self.head[slot];
            while edge != 0 {
                let i = (edge-1)/3;
                if !queued[i] { queue.push_back(i); queued[i] = true; }
                edge = self.next[edge];
            }
        }
        Ok(())
    }

    fn evaluate(&self, facts: Facts, depth: usize) -> Answer {
        let Some(&(slot, alternatives)) = self.choices.get(depth) else {
            if self.rules.iter().flatten().any(|&i| facts[i].is_none()) {
                return Answer::Uncertain;
            }
            return facts[self.goal].map_or(Answer::Uncertain, Answer::Value);
        };
        let mut answer = Answer::Conflict;
        for value in alternatives {
            let mut branch = facts;
            match bind(&mut branch, slot, value) {
                Err(()) => continue,
                Ok(true) if self.settle(&mut branch).is_err() => continue,
                Ok(_) => {}
            }
            match self.evaluate(branch, depth+1) {
                Answer::Uncertain => return Answer::Uncertain,
                Answer::Value(n) => {
                    if let Answer::Value(previous) = answer {
                        if previous != n { return Answer::Uncertain; }
                    }
                    answer = Answer::Value(n);
                }
                _ => {}
            }
            if alternatives[0] == alternatives[1] { break; }
        }
        answer
    }
}

fn number(s: Option<&str>) -> Option<i32> {
    let s = s?;
    if s.starts_with('+') { return None; }
    s.parse().ok()
}

fn slot(s: Option<&str>) -> Option<usize> {
    let token = s?.strip_prefix('v')?;
    if !token.as_bytes().first()?.is_ascii_digit() || (token.len()>1 && token.starts_with('0')) {
        return None;
    }
    token.parse().ok().filter(|&value| value < SLOTS)
}

fn solve(line: &str) -> Option<Answer> {
    if line.len() > 16384 { return None; }
    let mut model = Model { goal:SLOTS, rules:Vec::new(), choices:Vec::new(),
                            head:[0;SLOTS], next:[0;3*RULES+1] };
    let mut facts = [None; SLOTS];
    let mut conflict = false;
    for statement in line.split(';') {
        let mut words = statement.split_ascii_whitespace();
        let Some(op) = words.next() else { continue; };
        let a = slot(words.next())?;
        match op {
            "dream" if model.goal == SLOTS => model.goal = a,
            "remember" => {
                conflict |= bind(&mut facts,a,number(words.next())?).is_err();
            }
            "either" if model.choices.len() < CHOICES =>
                model.choices.push((a,[number(words.next())?,number(words.next())?])),
            "together" if model.rules.len() < RULES => {
                let b = slot(words.next())?;
                let c = slot(words.next())?;
                if a==b || a==c || b==c { return None; }
                let index = model.rules.len();
                model.rules.push([a,b,c]);
                for (j,key) in [a,b,c].into_iter().enumerate() {
                    let edge = 3*index+j+1;
                    model.next[edge] = model.head[key];
                    model.head[key] = edge;
                }
            }
            _ => return None,
        }
        if words.next().is_some() { return None; }
    }
    if model.goal == SLOTS { return None; }
    Some(if conflict || model.settle(&mut facts).is_err() {
        Answer::Conflict
    } else {
        model.evaluate(facts,0)
    })
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let file = File::open(args.next().ok_or(io::ErrorKind::InvalidInput)?)?;
    if args.next().is_some() { return Err(io::ErrorKind::InvalidInput.into()); }
    let mut out = BufWriter::new(io::stdout().lock());
    for line in BufReader::new(file).lines() {
        match solve(&line?).unwrap_or(Answer::Malformed) {
            Answer::Value(n) => writeln!(out, "{n}")?,
            Answer::Malformed => writeln!(out, "!2")?,
            Answer::Conflict => writeln!(out, "!3")?,
            Answer::Uncertain => writeln!(out, "!4")?,
        }
    }
    out.flush()
}
