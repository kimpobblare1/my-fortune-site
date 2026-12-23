//! 열두 띠와, 띠와 날 사이의 관계

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element { Wood, Fire, Earth, Metal, Water }
use Element::*;

impl Element {
    pub fn name(self) -> &'static str {
        match self { Wood => "목", Fire => "화", Earth => "토", Metal => "금", Water => "수" }
    }
    /// 나를 낳아 주는 오행 (상생)
    pub fn mother(self) -> Element {
        match self { Wood => Water, Fire => Wood, Earth => Fire, Metal => Earth, Water => Metal }
    }
    /// 하도(河圖)에서 이 오행에 배정한 두 숫자의 끝자리
    pub fn digits(self) -> [u32; 2] {
        match self { Water => [1, 6], Fire => [2, 7], Wood => [3, 8], Metal => [4, 9], Earth => [5, 0] }
    }
    pub fn of_stem(stem: usize) -> Element {
        [Wood, Fire, Earth, Metal, Water][stem / 2]
    }
}

pub struct Zodiac {
    pub slug: &'static str,
    pub name: &'static str,
    pub branch: &'static str,
    pub element: Element,
}

const fn z(slug: &'static str, name: &'static str, branch: &'static str, element: Element) -> Zodiac {
    Zodiac { slug, name, branch, element }
}

pub const ZODIAC: [Zodiac; 12] = [
    z("rat", "쥐", "자", Water), z("ox", "소", "축", Earth), z("tiger", "호랑이", "인", Wood),
    z("rabbit", "토끼", "묘", Wood), z("dragon", "용", "진", Earth), z("snake", "뱀", "사", Fire),
    z("horse", "말", "오", Fire), z("goat", "양", "미", Earth), z("monkey", "원숭이", "신", Metal),
    z("rooster", "닭", "유", Metal), z("dog", "개", "술", Earth), z("pig", "돼지", "해", Water),
];

/// 성인이 많이 찾는 출생연도만 (1936~2007)
pub fn birth_years(i: usize) -> Vec<i64> {
    (1936i64..=2007).filter(|y| (*y - 4).rem_euclid(12) as usize == i).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Relation { Pair, Trio, Clash, Harm, Friction, Same, Plain }
use Relation::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone { Good, Care, Plain }

/// 두 지지의 관계. 여러 관계가 겹치면 충 > 육합 > 삼합 > 해 > 형 순으로 하나만 쓴다.
pub fn relation(a: usize, b: usize) -> Relation {
    let (lo, hi) = (a.min(b), a.max(b));
    let diff = hi - lo;
    if diff == 6 { return Clash; }
    if (a + b) % 12 == 1 { return Pair; }
    if diff == 4 || diff == 8 { return Trio; }
    if (a + b) % 12 == 7 { return Harm; }
    let friction = matches!((lo, hi), (0, 3) | (2, 5) | (5, 8) | (1, 10) | (7, 10));
    if friction { return Friction; }
    if diff == 0 { return Same; }
    Plain
}

impl Relation {
    pub fn tone(self) -> Tone {
        match self { Pair | Trio => Tone::Good, Clash | Harm | Friction => Tone::Care, _ => Tone::Plain }
    }
    pub fn label(self) -> &'static str {
        match self {
            Pair => "육합", Trio => "삼합", Clash => "충", Harm => "해", Friction => "형",
            Same => "같은 띠 날", Relation::Plain => "보통",
        }
    }
    pub fn meaning(self) -> &'static str {
        match self {
            Pair => "열두 띠 가운데 가장 가까운 짝이에요. 부탁이나 약속, 미뤄 둔 이야기를 꺼내기 좋은 날로 봐요.",
            Trio => "셋이 모이면 큰 힘을 낸다는 사이예요. 여럿이 함께하는 일에 손이 맞는 날로 봐요.",
            Clash => "서로 마주 보고 부딪히는 자리예요. 큰 결정과 먼 이동은 시간을 넉넉히 잡아요.",
            Harm => "가까운 사이를 방해한다는 자리예요. 말이 잘못 전해지기 쉬우니 한 번 더 확인해요.",
            Friction => "서로 예민해진다는 자리예요. 서류와 돈 계산은 두 번 살펴요.",
            Same => "내 띠와 같은 날이에요. 기운이 겹치니 고집만 조금 내려놓으면 무난해요.",
            Relation::Plain => "특별히 걸리는 것이 없는 날이에요.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zodiac_has_the_right_number_of_ties() {
        for a in 0..12 {
            let count = |r| (0..12).filter(|&b| relation(a, b) == r).count();
            assert_eq!(count(Pair), 1);
            assert_eq!(count(Trio), 2);
            assert_eq!(count(Clash), 1);
            assert_eq!(count(Harm), 1);
            for b in 0..12 { assert_eq!(relation(a, b), relation(b, a)); }
        }
    }

    #[test]
    fn textbook_pairs() {
        assert_eq!(relation(0, 1), Pair); // 자축합
        assert_eq!(relation(5, 8), Pair); // 사신합
        assert_eq!(relation(8, 0), Trio); // 신자진
        assert_eq!(relation(0, 6), Clash); // 자오충
        assert_eq!(relation(9, 10), Harm); // 유술해
    }

    #[test]
    fn years() {
        assert!(birth_years(3).contains(&1963));
        assert!(birth_years(7).contains(&1967));
    }
}
