use std::cmp::Ordering;

#[derive(Clone, Debug, Hash, Copy)]
pub enum LyricType {
    Chorus(u8),
    Verse(u8),
    Bridge(u8),
}

impl Eq for LyricType {}
impl PartialEq for LyricType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Chorus(_), Self::Chorus(_))
            | (Self::Bridge(_), Self::Bridge(_))
            | (Self::Verse(_), Self::Verse(_)) => true,
            _ => false,
        }
    }
}

impl Default for LyricType {
    fn default() -> Self {
        Self::Verse(0)
    }
}
impl PartialOrd for LyricType {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (LyricType::Verse(_), LyricType::Bridge(_)) | (Self::Verse(_), Self::Chorus(_)) => {
                Some(Ordering::Less)
            }
            (LyricType::Chorus(_), LyricType::Verse(_)) => Some(Ordering::Greater),
            (LyricType::Chorus(_), LyricType::Bridge(_)) => Some(Ordering::Less),
            (LyricType::Bridge(_), LyricType::Chorus(_)) | (Self::Bridge(_), Self::Verse(_)) => {
                Some(Ordering::Greater)
            }
            (LyricType::Verse(a), LyricType::Verse(b))
            | (Self::Chorus(a), Self::Chorus(b))
            | (Self::Bridge(a), Self::Bridge(b))
                if a > b =>
            {
                Some(Ordering::Greater)
            }
            (LyricType::Verse(a), LyricType::Verse(b))
            | (Self::Chorus(a), Self::Chorus(b))
            | (Self::Bridge(a), Self::Bridge(b))
                if a < b =>
            {
                Some(Ordering::Less)
            }
            (LyricType::Verse(a), LyricType::Verse(b))
            | (Self::Chorus(a), Self::Chorus(b))
            | (Self::Bridge(a), Self::Bridge(b))
                if a == b =>
            {
                Some(Ordering::Equal)
            }
            (LyricType::Chorus(_), LyricType::Chorus(_)) => None,
            (LyricType::Verse(_), LyricType::Verse(_)) => None,
            (LyricType::Bridge(_), LyricType::Bridge(_)) => None,
        }
    }
}
impl Ord for LyricType {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (LyricType::Verse(_), LyricType::Bridge(_)) | (Self::Verse(_), Self::Chorus(_)) => {
                Ordering::Less
            }
            (LyricType::Chorus(_), LyricType::Verse(_)) => Ordering::Greater,
            (LyricType::Chorus(_), LyricType::Bridge(_)) => Ordering::Less,
            (LyricType::Bridge(_), LyricType::Chorus(_)) | (Self::Bridge(_), Self::Verse(_)) => {
                Ordering::Greater
            }
            (LyricType::Verse(a), LyricType::Verse(b))
            | (Self::Chorus(a), Self::Chorus(b))
            | (Self::Bridge(a), Self::Bridge(b))
                if a > b =>
            {
                Ordering::Greater
            }
            (LyricType::Verse(a), LyricType::Verse(b))
            | (Self::Chorus(a), Self::Chorus(b))
            | (Self::Bridge(a), Self::Bridge(b))
                if a < b =>
            {
                Ordering::Less
            }
            (LyricType::Verse(a), LyricType::Verse(b))
            | (Self::Chorus(a), Self::Chorus(b))
            | (Self::Bridge(a), Self::Bridge(b))
                if a == b =>
            {
                Ordering::Equal
            }
            (LyricType::Chorus(_), LyricType::Chorus(_)) => Ordering::Equal,
            (LyricType::Verse(_), LyricType::Verse(_)) => Ordering::Equal,
            (LyricType::Bridge(_), LyricType::Bridge(_)) => Ordering::Equal,
        }
    }
}
impl LyricType {
    pub fn from_desc(lyric_type: String, lyric_num: u8) -> LyricType {
        match lyric_type.as_str() {
            "Chorus" => LyricType::Chorus(lyric_num),
            "Bridge" => LyricType::Bridge(lyric_num),
            _ => LyricType::Verse(lyric_num),
        }
    }
    pub fn string(&self) -> &str {
        match self {
            LyricType::Chorus(_) => "Chorus",
            LyricType::Verse(_) => "Verse",
            LyricType::Bridge(_) => "Bridge",
        }
    }
    pub fn num(&self) -> u8 {
        match self {
            LyricType::Chorus(a) => *a,
            LyricType::Verse(a) => *a,
            LyricType::Bridge(a) => *a,
        }
    }
    pub fn complete(&self) -> String {
        match self {
            LyricType::Chorus(n) => format!("Chorus {}", n + 1),
            LyricType::Verse(n) => format!("Verse {}", n + 1),
            LyricType::Bridge(n) => format!("Bridge {}", n + 1),
        }
    }
    pub fn with(&self, count: u8) -> Self {
        match self {
            LyricType::Chorus(_) => Self::Chorus(count),
            LyricType::Verse(_) => Self::Verse(count),
            LyricType::Bridge(_) => Self::Bridge(count),
        }
    }
}
