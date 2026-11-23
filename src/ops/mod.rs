mod compl;
mod intersect;
mod union;

mod range;
mod scaling;
mod transl;

#[cfg(test)]
mod tests {
    use crate::*;

    fn instants() -> Box<[TimeValue]> {
        (0..100).map(|t| TimeValue::from_secs(t)).collect()
    }

    fn dates() -> Box<[Timestamp]> {
        instants()
            .iter()
            .map(|t| Timestamp::from_origin(*t))
            .collect()
    }

    #[test]
    pub fn union() {
        let t = instants();
        assert_eq!(
            "[1s,5s]",
            (TimeInterval::new(t[1], t[4]) | (t[3]..=t[5])).to_string()
        );
        assert_eq!("[1s,3s]U{7s}", (t[7] | (t[1]..=t[3])).to_string());
        let d = dates();
        assert_eq!(
            "[00:01,00:03]U{01:10}".to_string(),
            (d[70] | (d[1]..=d[3])).strftime("%M:%S")
        );
    }

    #[test]
    pub fn union2() {
        let a1 = TimeValue::from_ticks(82);
        let a2 = TimeValue::from_ticks(178);
        let b1 = TimeValue::from_ticks(179);
        let b2 = TimeValue::from_ticks(279);

        let a = TimeSet::convex(a1, a2);
        let b = TimeSet::convex(b1, b2);

        assert_eq!(a | b, TimeInterval::new(a1, b2));
    }

    #[test]
    pub fn union4() {
        let mut t1 = TimeSpans::empty();
        t1 |= TimeValue::from_hours(13)..=TimeValue::from_hours(14);
        t1 |= TimeValue::from_hours(22)..=TimeValue::from_hours(24);
        t1 |= TimeValue::from_hours(0)..=TimeValue::from_hours(2);

        let mut t2 = TimeSpans::empty();
        t2 |= TimeValue::from_hours(0)..=TimeValue::from_hours(2);
        t2 |= TimeValue::from_hours(13)..=TimeValue::from_hours(14);
        t2 |= TimeValue::from_hours(22)..=TimeValue::from_hours(24);
        assert_eq!(t1, t2);

        assert_eq!(TimeSpans::empty() | TimeSpans::all(), TimeSpans::all());
        assert_eq!(TimeSlots::empty() | TimeSlots::all(), TimeSlots::all());
    }

    #[test]
    pub fn intersection() {}

    #[test]
    pub fn complementary() {}

    #[test]
    pub fn mix() {}
}
