use regex::Regex;
use std::fs;
use std::collections::HashMap;

#[derive(Copy, Clone, Eq, PartialEq, Debug, Ord, PartialOrd)]
enum ButtonT<T> {
    Append(T),
    Times(T),
    DivideBy(T),
    To(T, T),
    Octal,
    Backspace,
}

type ButtKind = ButtonT<()>;
type Button = ButtonT<usize>;

fn parse_buttons(input: &str) -> impl Iterator<Item=Button> + '_ {
    let butts = [
        (ButtKind::Append(()),   Regex::new(r"\s*\[(\d+)\]").unwrap()),
        (ButtKind::Times(()),    Regex::new(r"\s*\[\*(\d+)\]").unwrap()),
        (ButtKind::DivideBy(()), Regex::new(r"\s*\[/(\d+)\]").unwrap()),
        (ButtKind::To((), ()),   Regex::new(r"\s*\[(\d+)->(\d+)\]").unwrap()),
        (ButtKind::Octal,        Regex::new(r"\s*\[oct\]").unwrap()),
        (ButtKind::Backspace,    Regex::new(r"\s*\[bksp\]").unwrap()),
    ];

    input.split(' ')
        .map(move |string| {
            for (kind, re) in &butts {
                if let Some(captures) = re.captures(string) {
                    return match kind {
                        ButtKind::Append(())   => Button::Append(captures[1].parse().expect(&captures[1])),
                        ButtKind::Times(())    => Button::Times(captures[1].parse().expect(&captures[1])),
                        ButtKind::DivideBy(()) => Button::DivideBy(captures[1].parse().expect(&captures[1])),
                        ButtKind::To((), ())   => Button::To(captures[1].parse().expect(&captures[1]), captures[2].parse().expect(&captures[2])),
                        ButtKind::Octal        => Button::Octal,
                        ButtKind::Backspace    => Button::Backspace,
                    }
                }
            }
            panic!("no ifs, ands, or butts: {string:?}");
        })
}

fn press(value: usize, butt: Button) -> usize {
    let new = match butt {
        Button::Append(x)   => format!("{value}{x}").parse().unwrap(),
        Button::Times(x)    => value * x,
        Button::DivideBy(x) => value / x,
        Button::To(x, y)    => format!("{value}").replace(&format!("{x}"), &format!("{y}")).parse().unwrap(),
        Button::Octal       => format!("{value:o}").parse().unwrap(),
        Button::Backspace   => {
            let chars = format!("{value}");
            let mut chars = chars.chars();
            chars.next_back();
            let chars = chars.as_str();
            if chars == "" {
                0
            } else {
                chars.parse().unwrap()
            }
        },
    };
    if new >= 10000 {
        value
    } else {
        new
    }
}

fn eval<'a>(butts: impl Iterator<Item=&'a Button>) -> usize {
    let mut value = 0;
    for butt in butts {
        value = press(value, *butt);
    }
    value
}

struct Sequences<'a, T> {
    items: &'a [T],
    choices: Vec<usize>,
}

impl<'a, T> Sequences<'a, T> {
    fn new(items: &'a [T], length: usize) -> Self {
        Self {
            items,
            choices: vec![0; length],
        }
    }
}

impl<'a, T> Iterator for Sequences<'a, T> {
    type Item = Vec<&'a T>;

    fn next(&mut self) -> Option<Vec<&'a T>> {
        let seq = self.choices.iter().map(|i| &self.items[*i]).collect();
        for i in 0..self.choices.len() {
            if self.choices[i] == self.items.len() - 1 {
                self.choices[i] = 0;
            } else {
                self.choices[i] += 1;
                return Some(seq);
            }
        }
        None
    }
}

fn part1(butts: &Vec<Button>) -> usize {
    let mut results = HashMap::new();
    for seq in Sequences::new(butts, 1).chain(Sequences::new(butts, 2)).chain(Sequences::new(butts, 3)) {
        let result = eval(seq.iter().map(|x| *x));
        results.insert(result, seq);
    }
    let mut results: Vec<_> = results.into_iter().collect();
    results.sort();
    let mut sum = 0;
    for (result, seq) in results {
        sum += result;
    }
    sum
}

fn part2(butts: &Vec<Button>) -> usize {
    let mut visited = [false; 10000];
    visited[0] = true;
    let mut to_visit = vec![0];
    while to_visit.len() > 0 {
        let Some(value) = to_visit.pop() else { panic!("wat") };
        for butt in butts {
            let new = press(value, *butt);
            if !visited[new] {
                visited[new] = true;
                to_visit.push(new);
            }
        }
    }
    let mut sum = 0;
    for (value, ok) in visited.into_iter().enumerate() {
        if ok {
            sum += value;
        }
    }
    sum
}

fn main() {
    let input = fs::read_to_string("dat/d5.txt").unwrap();
    let butts: Vec<_> = parse_buttons(&input).collect();

    println!("{}", part1(&butts));
    println!("{}", part2(&butts));
}
