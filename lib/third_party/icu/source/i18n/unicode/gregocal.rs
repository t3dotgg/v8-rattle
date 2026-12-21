// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// Copyright (C) 1997-2013, International Business Machines Corporation and others.
// All Rights Reserved.
// *******************************************************************************
//
// File GREGOCAL.H
//
// Modification History:
//
//   Date        Name        Description
//   04/22/97    aliu        Overhauled header.
//    07/28/98    stephen        Sync with JDK 1.2
//    09/04/98    stephen        Re-sync with JDK 8/31 putback
//    09/14/98    stephen        Changed type of kOneDay, kOneWeek to double.
//                            Fixed bug in roll()
//   10/15/99    aliu        Fixed j31, incorrect WEEK_OF_YEAR computation.
//                           Added documentation of WEEK_OF_YEAR computation.
//   10/15/99    aliu        Fixed j32, cannot set date to Feb 29 2000 AD.
//                           {JDK bug 4210209 4209272}
//   11/07/2003  srl         Update, clean up documentation.
// *******************************************************************************
//
// From third_party/icu/source/i18n/unicode/gregocal.h

use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Concrete class which provides the standard calendar used by most of the world.
/// <P>
/// The standard (Gregorian) calendar has 2 eras, BC and AD.
/// <P>
/// This implementation handles a single discontinuity, which corresponds by default to
/// the date the Gregorian calendar was originally instituted (October 15, 1582). Not all
/// countries adopted the Gregorian calendar then, so this cutover date may be changed by
/// the caller.
/// <P>
/// Prior to the institution of the Gregorian Calendar, New Year's Day was March 25. To
/// avoid confusion, this Calendar always uses January 1. A manual adjustment may be made
/// if desired for dates that are prior to the Gregorian changeover and which fall
/// between January 1 and March 24.
///
/// <p>Values calculated for the <code>WEEK_OF_YEAR</code> field range from 1 to
/// 53.  Week 1 for a year is the first week that contains at least
/// <code>getMinimalDaysInFirstWeek()</code> days from that year.  It thus
/// depends on the values of <code>getMinimalDaysInFirstWeek()</code>,
/// <code>getFirstDayOfWeek()</code>, and the day of the week of January 1.
/// Weeks between week 1 of one year and week 1 of the following year are
/// numbered sequentially from 2 to 52 or 53 (as needed).
///
/// <p>For example, January 1, 1998 was a Thursday.  If
/// <code>getFirstDayOfWeek()</code> is <code>MONDAY</code> and
/// <code>getMinimalDaysInFirstWeek()</code> is 4 (these are the values
/// reflecting ISO 8601 and many national standards), then week 1 of 1998 starts
/// on December 29, 1997, and ends on January 4, 1998.  If, however,
/// <code>getFirstDayOfWeek()</code> is <code>SUNDAY</code>, then week 1 of 1998
/// starts on January 4, 1998, and ends on January 10, 1998; the first three days
/// of 1998 then are part of week 53 of 1997.
///
/// <p>Example for using GregorianCalendar:
/// <pre>
/// \code
///    // get the supported ids for GMT-08:00 (Pacific Standard Time)
///    UErrorCode success = U_ZERO_ERROR;
///    const StringEnumeration *ids = TimeZone::createEnumeration(-8 * 60 * 60 * 1000, success);
///    // if no ids were returned, something is wrong. get out.
///    if (U_FAILURE(success)) {
///        return;
///    }
///
///    // begin output
///    cout << "Current Time" << endl;
///
///    // create a Pacific Standard Time time zone
///    SimpleTimeZone* pdt = new SimpleTimeZone(-8 * 60 * 60 * 1000, ids->unext(nullptr, success)));
///
///    // set up rules for daylight savings time
///    pdt->setStartRule(UCAL_MARCH, 1, UCAL_SUNDAY, 2 * 60 * 60 * 1000);
///    pdt->setEndRule(UCAL_NOVEMBER, 2, UCAL_SUNDAY, 2 * 60 * 60 * 1000);
///
///    // create a GregorianCalendar with the Pacific Daylight time zone
///    // and the current date and time
///    Calendar* calendar = new GregorianCalendar( pdt, success );
///
///    // print out a bunch of interesting things
///    cout << "ERA: " << calendar->get( UCAL_ERA, success ) << endl;
///    cout << "YEAR: " << calendar->get( UCAL_YEAR, success ) << endl;
///    cout << "MONTH: " << calendar->get( UCAL_MONTH, success ) << endl;
///    cout << "WEEK_OF_YEAR: " << calendar->get( UCAL_WEEK_OF_YEAR, success ) << endl;
///    cout << "WEEK_OF_MONTH: " << calendar->get( UCAL_WEEK_OF_MONTH, success ) << endl;
///    cout << "DATE: " << calendar->get( UCAL_DATE, success ) << endl;
///    cout << "DAY_OF_MONTH: " << calendar->get( UCAL_DAY_OF_MONTH, success ) << endl;
///    cout << "DAY_OF_YEAR: " << calendar->get( UCAL_DAY_OF_YEAR, success ) << endl;
///    cout << "DAY_OF_WEEK: " << calendar->get( UCAL_DAY_OF_WEEK, success ) << endl;
///    cout << "DAY_OF_WEEK_IN_MONTH: " << calendar->get( UCAL_DAY_OF_WEEK_IN_MONTH, success ) << endl;
///    cout << "AM_PM: " << calendar->get( UCAL_AM_PM, success ) << endl;
///    cout << "HOUR: " << calendar->get( UCAL_HOUR, success ) << endl;
///    cout << "HOUR_OF_DAY: " << calendar->get( UCAL_HOUR_OF_DAY, success ) << endl;
///    cout << "MINUTE: " << calendar->get( UCAL_MINUTE, success ) << endl;
///    cout << "SECOND: " << calendar->get( UCAL_SECOND, success ) << endl;
///    cout << "MILLISECOND: " << calendar->get( UCAL_MILLISECOND, success ) << endl;
///    cout << "ZONE_OFFSET: " << (calendar->get( UCAL_ZONE_OFFSET, success )/(60*60*1000)) << endl;
///    cout << "DST_OFFSET: " << (calendar->get( UCAL_DST_OFFSET, success )/(60*60*1000)) << endl;
///
///    cout << "Current Time, with hour reset to 3" << endl;
///    calendar->clear(UCAL_HOUR_OF_DAY); // so doesn't override
///    calendar->set(UCAL_HOUR, 3);
///    cout << "ERA: " << calendar->get( UCAL_ERA, success ) << endl;
///    cout << "YEAR: " << calendar->get( UCAL_YEAR, success ) << endl;
///    cout << "MONTH: " << calendar->get( UCAL_MONTH, success ) << endl;
///    cout << "WEEK_OF_YEAR: " << calendar->get( UCAL_WEEK_OF_YEAR, success ) << endl;
///    cout << "WEEK_OF_MONTH: " << calendar->get( UCAL_WEEK_OF_MONTH, success ) << endl;
///    cout << "DATE: " << calendar->get( UCAL_DATE, success ) << endl;
///    cout << "DAY_OF_MONTH: " << calendar->get( UCAL_DAY_OF_MONTH, success ) << endl;
///    cout << "DAY_OF_YEAR: " << calendar->get( UCAL_DAY_OF_YEAR, success ) << endl;
///    cout << "DAY_OF_WEEK: " << calendar->get( UCAL_DAY_OF_WEEK, success ) << endl;
///    cout << "DAY_OF_WEEK_IN_MONTH: " << calendar->get( UCAL_DAY_OF_WEEK_IN_MONTH, success ) << endl;
///    cout << "AM_PM: " << calendar->get( UCAL_AM_PM, success ) << endl;
///    cout << "HOUR: " << calendar->get( UCAL_HOUR, success ) << endl;
///    cout << "HOUR_OF_DAY: " << calendar->get( UCAL_HOUR_OF_DAY, success ) << endl;
///    cout << "MINUTE: " << calendar->get( UCAL_MINUTE, success ) << endl;
///    cout << "SECOND: " << calendar->get( UCAL_SECOND, success ) << endl;
///    cout << "MILLISECOND: " << calendar->get( UCAL_MILLISECOND, success ) << endl;
///    cout << "ZONE_OFFSET: " << (calendar->get( UCAL_ZONE_OFFSET, success )/(60*60*1000)) << endl; // in hours
///    cout << "DST_OFFSET: " << (calendar->get( UCAL_DST_OFFSET, success )/(60*60*1000)) << endl; // in hours
///
///    if (U_FAILURE(success)) {
///        cout << "An error occurred. success=" << u_errorName(success) << endl;
///    }
///
///    delete ids;
///    delete calendar; // also deletes pdt
/// \endcode
/// </pre>
/// @stable ICU 2.0
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GregorianCalendar {
    pub base: Calendar,
    /// The point at which the Gregorian calendar rules are used, measured in
    /// milliseconds from the standard epoch.  Default is October 15, 1582
    /// (Gregorian) 00:00:00 UTC, that is, October 4, 1582 (Julian) is followed
    /// by October 15, 1582 (Gregorian).  This corresponds to Julian day number
    /// 2299161. This is measured from the standard epoch, not in Julian Days.
    pub f_gregorian_cutover: f64,
    /// Julian day number of the Gregorian cutover
    pub f_cutover_julian_day: i32,
    /// The year of the gregorianCutover, with 0 representing
    /// 1 BC, -1 representing 2 BC, etc.
    /// = 1582;
    pub f_gregorian_cutover_year: i32,
    /// Used by handleComputeJulianDay() and handleComputeMonthStart().
    /// Temporary field indicating whether the calendar is currently Gregorian as opposed to Julian.
    pub f_is_gregorian: i8,
    /// Used by handleComputeJulianDay() and handleComputeMonthStart().
    /// Temporary field indicating that the sense of the gregorian cutover should be inverted
    /// to handle certain calculations on and around the cutover date.
    pub f_invert_gregorian: i8,
}

rt::derives!(GregorianCalendar, base: Calendar);
