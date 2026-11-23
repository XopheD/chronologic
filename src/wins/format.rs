use crate::*;
use std::fmt;
use std::fmt::Write;

pub trait TimeFormat {
    fn strftime(&self, timefmt: &str) -> String;
}

impl<X: InnerTimeFormat> TimeFormat for X {
    fn strftime(&self, timefmt: &str) -> String {
        let mut formatted = String::new();
        let _ = self.inner_strftime(&mut formatted, timefmt);
        formatted
    }
}

pub(crate) trait InnerTimeFormat {
    fn inner_strftime(&self, f: &mut String, timefmt: &str) -> fmt::Result;
}

impl InnerTimeFormat for Timestamp {
    fn inner_strftime(&self, f: &mut String, timefmt: &str) -> fmt::Result {
        let ts = jiff::Timestamp::strftime(&(*self).into(), timefmt);
        f.write_fmt(format_args!("{ts}"))
    }
}

impl InnerTimeFormat for TimeSlot {
    fn inner_strftime(&self, f: &mut String, timefmt: &str) -> fmt::Result {
        if self.is_empty() {
            write!(f, "{{}}")
        } else if self.is_singleton() {
            f.write_char('{')?;
            self.lower_bound().inner_strftime(f, timefmt)?;
            f.write_char('}')
        } else if self.is_low_bounded() {
            if self.is_up_bounded() {
                f.write_char('[')?;
                self.lower_bound().inner_strftime(f, timefmt)?;
                f.write_char(',')?;
                self.upper_bound().inner_strftime(f, timefmt)?;
                f.write_char(']')
            } else {
                f.write_char('[')?;
                self.lower_bound().inner_strftime(f, timefmt)?;
                f.write_str(",+oo[")
            }
        } else if self.is_up_bounded() {
            f.write_str("]-oo,")?;
            self.upper_bound().inner_strftime(f, timefmt)?;
            f.write_char(']')
        } else {
            f.write_str("]-oo,+oo[")
        }
    }
}

impl InnerTimeFormat for TimeSlots {
    fn inner_strftime(&self, f: &mut String, timefmt: &str) -> fmt::Result {
        let mut iter = self.iter();
        if let Some(first) = iter.next() {
            first.inner_strftime(f, timefmt)?;
            iter.try_for_each(|i| {
                f.write_char('U')?;
                i.inner_strftime(f, timefmt)
            })
        } else {
            f.write_str("{}") /* empty set */
        }
    }
}

#[deprecated]
pub trait TimeSetFormat {
    fn format_timeset(&self, timefmt: &str) -> String;
}

#[deprecated]
pub trait TimePointFormat {
    fn format_timepoint(self, timefmt: &str) -> String;
}

#[allow(deprecated)]
impl TimePointFormat for TimeValue {
    fn format_timepoint(self, _timefmt: &str) -> String {
        if self.is_positive() {
            format_duration(self.as_ticks())
        } else {
            format!("- {}", format_duration(-self.as_ticks()))
        }
    }
}

#[allow(deprecated)]
impl TimePointFormat for Timestamp {
    fn format_timepoint(self, timefmt: &str) -> String {
        self.strftime(timefmt)
    }
}

fn format_duration(mut t: i64) -> String {
    let mut buffer = String::new();
    if t < 0 {
        let _ = buffer.write_str("- ");
        t = -t;
    }
    assert!(t >= 0);
    let mut nanos = TimeValue::from_ticks(t).subsec_nanos();
    let _remaining_ticks = t - TimeValue::from_nanos(nanos as i64).as_ticks();

    fn concat_unit<F: Fn(i64) -> TimeValue>(
        buffer: &mut String,
        ticks: i64,
        convert: F,
        unit: &str,
    ) -> i64 {
        let x = ticks / (convert)(1).as_ticks();
        if x == 0 {
            ticks
        } else {
            let _ = buffer.write_fmt(format_args!("{x}{unit} "));
            ticks - (convert)(x).as_ticks()
        }
    }
    if t == 0 {
        let _ = buffer.write_char('0');
    }
    let ticks = concat_unit(&mut buffer, t, TimeValue::from_years, "y");
    let ticks = concat_unit(&mut buffer, ticks, TimeValue::from_months, "mo");
    let ticks = concat_unit(&mut buffer, ticks, TimeValue::from_days, "d");
    let ticks = concat_unit(&mut buffer, ticks, TimeValue::from_hours, "h");
    let ticks = concat_unit(&mut buffer, ticks, TimeValue::from_mins, "min");
    let _ = concat_unit(&mut buffer, ticks, TimeValue::from_secs, "s");

    if nanos > 1_000_000 {
        let _ = buffer.write_fmt(format_args!("{}ms ", nanos / 1_000_000));
        nanos %= 1_000_000;
    }
    if nanos > 1_000 {
        let _ = buffer.write_fmt(format_args!("{}us ", nanos / 1_000));
        nanos %= 1_000;
    }
    if nanos > 0 {
        let _ = buffer.write_fmt(format_args!("{}ns ", nanos));
    }
    /*
    todo: displaying type with format %t
    if remaining_ticks != 0 {
        str = format!("{}{}t ", str, remaining_ticks);
    }
    */

    if buffer.pop().is_none() {
        "0".to_string()
    } else {
        buffer
    }
}

#[deprecated]
#[allow(deprecated)]
fn format_timeslot<TW: TimeConvex>(tw: &TW, timefmt: &str) -> String
where
    TW::TimePoint: TimePointFormat,
{
    if tw.is_empty() {
        "{{}}".to_string()
    } else if tw.is_singleton() {
        format!("{{{}}}", tw.lower_bound().format_timepoint(timefmt))
    } else if tw.is_low_bounded() {
        if tw.is_up_bounded() {
            format!(
                "[{},{}]",
                tw.lower_bound().format_timepoint(timefmt),
                tw.upper_bound().format_timepoint(timefmt)
            )
        } else {
            format!("[{},+oo[", tw.lower_bound().format_timepoint(timefmt))
        }
    } else if tw.is_up_bounded() {
        format!("]-oo,{}]", tw.upper_bound().format_timepoint(timefmt))
    } else {
        "]-oo,+oo[".to_string()
    }
}

#[allow(deprecated)]
impl<TW: TimeWindow> TimeSetFormat for TW
where
    TW::TimePoint: TimePointFormat,
{
    fn format_timeset(&self, timefmt: &str) -> String {
        let mut iter = self.iter();
        if let Some(first) = iter.next() {
            iter.fold(format_timeslot(&first, timefmt), |s, i| {
                s + "U" + &format_timeslot(&i, timefmt)
            })
        } else {
            "{{}}".to_string() /* empty set */
        }
    }
}

impl Debug for TimeValue {
    #[allow(clippy::collapsible_else_if)]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        if self.0 >= 0 {
            if self.is_future_infinite() {
                write!(formatter, "+oo")
            } else {
                write!(formatter, "{:?}", self.0)
            }
        } else {
            if self.is_past_infinite() {
                write!(formatter, "-oo")
            } else {
                write!(formatter, "{:?}", self.0)
            }
        }
    }
}

impl fmt::Display for TimeValue {
    #[allow(clippy::collapsible_else_if)]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        if self.0 >= 0 {
            if self.is_future_infinite() {
                write!(formatter, "+oo")
            } else {
                write!(formatter, "{}", format_duration(self.as_ticks()))
            }
        } else {
            if self.is_past_infinite() {
                write!(formatter, "-oo")
            } else {
                write!(formatter, "- {}", format_duration(-self.as_ticks()))
            }
        }
    }
}

impl fmt::Debug for Timestamp {
    #[inline]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "t={:?}", self.0)
    }
}

impl fmt::Display for Timestamp {
    #[allow(clippy::collapsible_else_if)]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        if self.0.is_positive() {
            if self.is_future_infinite() {
                write!(formatter, "+oo")
            } else {
                let nanos = self.0.subsec_nanos();
                if nanos == 0 {
                    write!(formatter, "{}", self.strftime("%F %T UTC"))
                } else if nanos % 1000000 == 0 {
                    write!(formatter, "{}", self.strftime("%F %T%.3f UTC"))
                } else if nanos % 1000 == 0 {
                    write!(formatter, "{}", self.strftime("%F %T%.6f UTC"))
                } else {
                    write!(formatter, "{}", self.strftime("%F %T%.9f UTC"))
                }
            }
        } else {
            if self.is_past_infinite() {
                write!(formatter, "-oo")
            } else {
                write!(formatter, "{} before 1970-01-01 00:00:00 UTC", -self.0)
            }
        }
    }
}

impl<T: TimePoint + fmt::Debug> fmt::Debug for TimeInterval<T> {
    #[allow(clippy::collapsible_else_if)]
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        if self.is_low_bounded() {
            if self.is_up_bounded() {
                if self.lower == self.upper {
                    write!(formatter, "{{{:?}}}", self.lower)
                } else {
                    write!(formatter, "[{:?},{:?}]", self.lower, self.upper)
                }
            } else {
                write!(formatter, "[{:?},+oo[", self.lower)
            }
        } else {
            if self.is_up_bounded() {
                write!(formatter, "]-oo,{:?}]", self.upper)
            } else {
                write!(formatter, "]-oo,+oo[")
            }
        }
    }
}

impl<T: TimePoint + fmt::Display> fmt::Display for TimeInterval<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        if self.is_empty() {
            write!(formatter, "{{}}")
        } else if self.is_singleton() {
            write!(formatter, "{{{}}}", self.lower)
        } else if self.is_low_bounded() {
            if self.is_up_bounded() {
                write!(formatter, "[{},{}]", self.lower, self.upper)
            } else {
                write!(formatter, "[{},+oo[", self.lower)
            }
        } else if self.is_up_bounded() {
            write!(formatter, "]-oo,{}]", self.upper)
        } else {
            write!(formatter, "]-oo,+oo[")
        }
    }
}

impl<T: TimePoint + fmt::Debug> fmt::Debug for TimeSet<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        let mut iter = self.0.iter();
        if let Some(first) = iter.next() {
            write!(formatter, "{:?}", first)?;
            iter.try_for_each(|tw| write!(formatter, "U{:?}", tw))
        } else {
            write!(formatter, "{{}}") /* empty set */
        }
    }
}

impl<T: TimePoint + fmt::Display> fmt::Display for TimeSet<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        let mut iter = self.0.iter();
        if let Some(first) = iter.next() {
            write!(formatter, "{}", first)?;
            iter.try_for_each(|tw| write!(formatter, "U{}", tw))
        } else {
            write!(formatter, "{{}}") /* empty set */
        }
    }
}

impl Timestamp {
    pub fn strptime(timefmt: &str, input: &str) -> Result<Self, String> {
        jiff::Timestamp::strptime(timefmt, input)
            .map(|ts| ts.into())
            .map_err(|err| err.to_string())
    }
}
