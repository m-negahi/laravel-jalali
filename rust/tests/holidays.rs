//! The changes to the holidays are the process's, so they have a test binary of their own.

use laravel_jalali::{JalaliDate, Period, holidays_known, jalali, set_holidays};

#[test]
fn the_official_holidays_can_change() {
    // The numbers that the official calendars of these years have.
    for (year, days) in [(1403, 27), (1404, 26), (1405, 26), (1406, 27)] {
        assert_eq!(Period::year(year).holidays().len(), days, "{year}");
        assert!(holidays_known(year));
    }
    assert!(!holidays_known(1407));
    assert_eq!(Period::year(1407).holidays().len(), 10);
    assert_eq!(Period::year(1408).holidays().len(), 11);

    assert_eq!(jalali!(1405 / 1 / 1).holiday().unwrap(), "آغاز نوروز، عید فطر");
    assert_eq!(jalali!(1405 / 10 / 5).holiday(), None);
    assert!(jalali!(1405 / 10 / 16).at(9, 0, 0).unwrap().is_holiday());

    // 16 Dey 1405 is a Wednesday, before the weekend.
    let tuesday = jalali!(1405 / 10 / 15);
    assert!(tuesday.is_working_day());
    assert_eq!(tuesday.add_working_days(1), jalali!(1405 / 10 / 19));
    assert_eq!(jalali!(1405 / 10 / 19).add_working_days(-1), tuesday);
    assert_eq!(tuesday.add_working_days(0), tuesday);
    assert_eq!(jalali!(1405 / 12 / 28).add_working_days(1), jalali!(1406 / 1 / 7));
    assert_eq!(JalaliDate::MAX.add_working_days(3), JalaliDate::MAX);

    let dey = Period::month(1405, 10);
    assert_eq!(dey.working_days(), 20);
    assert_eq!(dey.holidays()[0].date, jalali!(1405 / 10 / 2));

    set_holidays([
        (jalali!(1405 / 10 / 15), "تعطیلی شرکت"),
        (jalali!(1405 / 10 / 16), ""),
        (jalali!(1407 / 1 / 5), "عید"),
    ]);
    assert_eq!(tuesday.holiday().unwrap(), "تعطیلی شرکت");
    assert!(jalali!(1405 / 10 / 16).is_working_day());
    assert!(jalali!(1405 / 10 / 2).is_holiday());
    assert!(holidays_known(1407));

    set_holidays::<String>([]);
    assert!(tuesday.is_working_day());
    assert!(jalali!(1405 / 10 / 16).is_holiday());
}
