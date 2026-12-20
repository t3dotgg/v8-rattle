// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/date/date-cache-unittest.cc

use crate::imports::{adopt_default, create_enumeration, create_time_zone};
use crate::lib::memory::{
    UniquePtrDateCacheAdoptDefaultFirstTest, UniquePtrDateCacheAdoptDefaultMixedTest, UniquePtrStringEnumeration,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumerationVtable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::date::date::DateCache;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

/// A recent time for the test.
/// 2019-05-08T04:16:04.845Z
pub const START_TIME: isize = 1557288964845;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptDefaultThread {
    pub base: Thread,
}

impl AdoptDefaultThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"AdoptDefault".as_ptr(), 0));
        (*this).base.vptr = &raw const ADOPT_DEFAULT_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::printf(c"AdoptDefaultThread Start\n".as_ptr(), rt::va!());
        rt::scoped!(UniquePtrStringEnumeration, timezones = UniquePtrStringEnumeration::with_p(create_enumeration()));
        let mut status = U_ZERO_ERROR;
        let object = timezones.arrow();
        let timezone: *const UnicodeString =
            ((**(object as *const *const StringEnumerationVtable)).snext)(object, &raw mut status);
        adopt_default(create_time_zone(timezone));
        rt::printf(c"AdoptDefaultThread End\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptDefaultThreadVtable {
    pub destroy: unsafe fn(*mut AdoptDefaultThread),
    pub delete: unsafe fn(*mut AdoptDefaultThread),
    pub run: unsafe fn(*mut AdoptDefaultThread),
    pub notify_started_and_dispatch: unsafe fn(*mut AdoptDefaultThread),
    pub dispatch: unsafe fn(*mut AdoptDefaultThread),
}

impl rt::Destroy for AdoptDefaultThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdoptDefaultThread) { AdoptDefaultThread::destroy(this) }
}

pub static ADOPT_DEFAULT_THREAD_VTABLE: rt::Const<(rt::VTable<AdoptDefaultThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdoptDefaultThreadVtable {
            destroy: AdoptDefaultThread::destroy,
            delete: |p0| unsafe {
                AdoptDefaultThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: AdoptDefaultThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetLocalOffsetFromOSThread {
    pub base: Thread,
    pub utc: bool,
}

impl GetLocalOffsetFromOSThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, utc: bool) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"GetLocalOffsetFromOS".as_ptr(), 0));
        (*this).base.vptr = &raw const GET_LOCAL_OFFSET_FROM_OS_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).utc = utc;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::printf(c"GetLocalOffsetFromOSThread Start\n".as_ptr(), rt::va!());
        rt::object!(date_cache = DateCache::construct());
        DateCache::get_local_offset_from_os(date_cache, START_TIME, (*this).utc);
        rt::printf(c"GetLocalOffsetFromOSThread End\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetLocalOffsetFromOSThreadVtable {
    pub destroy: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub delete: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub run: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub notify_started_and_dispatch: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub dispatch: unsafe fn(*mut GetLocalOffsetFromOSThread),
}

impl rt::Destroy for GetLocalOffsetFromOSThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetLocalOffsetFromOSThread) { GetLocalOffsetFromOSThread::destroy(this) }
}

pub static GET_LOCAL_OFFSET_FROM_OS_THREAD_VTABLE: rt::Const<(rt::VTable<GetLocalOffsetFromOSThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GetLocalOffsetFromOSThreadVtable {
            destroy: GetLocalOffsetFromOSThread::destroy,
            delete: |p0| unsafe {
                GetLocalOffsetFromOSThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: GetLocalOffsetFromOSThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalTimezoneThread {
    pub base: Thread,
}

impl LocalTimezoneThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"LocalTimezone".as_ptr(), 0));
        (*this).base.vptr = &raw const LOCAL_TIMEZONE_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::printf(c"LocalTimezoneThread Start\n".as_ptr(), rt::va!());
        rt::object!(date_cache = DateCache::construct());
        DateCache::local_timezone(date_cache, START_TIME);
        rt::printf(c"LocalTimezoneThread End\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalTimezoneThreadVtable {
    pub destroy: unsafe fn(*mut LocalTimezoneThread),
    pub delete: unsafe fn(*mut LocalTimezoneThread),
    pub run: unsafe fn(*mut LocalTimezoneThread),
    pub notify_started_and_dispatch: unsafe fn(*mut LocalTimezoneThread),
    pub dispatch: unsafe fn(*mut LocalTimezoneThread),
}

impl rt::Destroy for LocalTimezoneThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalTimezoneThread) { LocalTimezoneThread::destroy(this) }
}

pub static LOCAL_TIMEZONE_THREAD_VTABLE: rt::Const<(rt::VTable<LocalTimezoneThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalTimezoneThreadVtable {
            destroy: LocalTimezoneThread::destroy,
            delete: |p0| unsafe {
                LocalTimezoneThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LocalTimezoneThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheAdoptDefaultFirstTest {
    pub base: Test,
}

impl DateCacheAdoptDefaultFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t1 = AdoptDefaultThread::construct());
        rt::object!(t2 = GetLocalOffsetFromOSThread::construct(true));
        rt::object!(t3 = GetLocalOffsetFromOSThread::construct(false));
        rt::object!(t4 = LocalTimezoneThread::construct());
        // The AdoptDefaultFirst will always pass. Just a test to ensure
        // our testing code itself is correct.
        // We finish all the operation AdoptDefaultThread before
        // running all other thread so it won't show the problem of
        // AdoptDefault trashing newly create default.
        check!(Thread::start(t1 as *mut Thread), c"t1.Start()");
        Thread::join(t1 as *mut Thread);
        check!(Thread::start(t2 as *mut Thread), c"t2.Start()");
        check!(Thread::start(t3 as *mut Thread), c"t3.Start()");
        check!(Thread::start(t4 as *mut Thread), c"t4.Start()");
        Thread::join(t2 as *mut Thread);
        Thread::join(t3 as *mut Thread);
        Thread::join(t4 as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDateCacheAdoptDefaultFirstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DateCache".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AdoptDefaultFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                61,
            ),
            UniquePtrDateCacheAdoptDefaultFirstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DateCacheAdoptDefaultFirstTest>>(
                    TestFactoryImplVtable::<DateCacheAdoptDefaultFirstTest>::new_date_cache_adopt_default_first_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateCacheAdoptDefaultFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DATE_CACHE_ADOPT_DEFAULT_FIRST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheAdoptDefaultFirstTestVtable {
    pub destroy: unsafe fn(*mut DateCacheAdoptDefaultFirstTest),
    pub delete: unsafe fn(*mut DateCacheAdoptDefaultFirstTest),
    pub set_up: unsafe fn(*mut DateCacheAdoptDefaultFirstTest),
    pub tear_down: unsafe fn(*mut DateCacheAdoptDefaultFirstTest),
    pub test_body: unsafe fn(*mut DateCacheAdoptDefaultFirstTest),
    pub setup: unsafe fn(*mut DateCacheAdoptDefaultFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DATE_CACHE_ADOPT_DEFAULT_FIRST_TEST_VTABLE: rt::Const<(rt::VTable<DateCacheAdoptDefaultFirstTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DateCacheAdoptDefaultFirstTestVtable {
            destroy: DateCacheAdoptDefaultFirstTest::destroy,
            delete: |p0| unsafe {
                DateCacheAdoptDefaultFirstTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DateCacheAdoptDefaultFirstTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheAdoptDefaultMixedTest {
    pub base: Test,
}

impl DateCacheAdoptDefaultMixedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t1 = AdoptDefaultThread::construct());
        rt::object!(t2 = GetLocalOffsetFromOSThread::construct(true));
        rt::object!(t3 = GetLocalOffsetFromOSThread::construct(false));
        rt::object!(t4 = LocalTimezoneThread::construct());
        // The AdoptDefaultMixed run AdoptDefaultThread concurrently
        // with other thread so if the AdoptDefault is not thread safe
        // it will cause crash in other thread because the TimeZone
        // newly created by createDefault could be trashed by AdoptDefault
        // while a deleted DEFAULT_ZONE got cloned.
        check!(Thread::start(t1 as *mut Thread), c"t1.Start()");
        check!(Thread::start(t2 as *mut Thread), c"t2.Start()");
        check!(Thread::start(t3 as *mut Thread), c"t3.Start()");
        check!(Thread::start(t4 as *mut Thread), c"t4.Start()");
        Thread::join(t1 as *mut Thread);
        Thread::join(t2 as *mut Thread);
        Thread::join(t3 as *mut Thread);
        Thread::join(t4 as *mut Thread);
    }
}

pub static DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_date_cache_adopt_default_mixed_test_test_info() {
    *DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDateCacheAdoptDefaultMixedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DateCache".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AdoptDefaultMixed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrDateCacheAdoptDefaultMixedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DateCacheAdoptDefaultMixedTest>>(
                    TestFactoryImplVtable::<DateCacheAdoptDefaultMixedTest>::new_date_cache_adopt_default_mixed_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateCacheAdoptDefaultMixedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheAdoptDefaultMixedTestVtable {
    pub destroy: unsafe fn(*mut DateCacheAdoptDefaultMixedTest),
    pub delete: unsafe fn(*mut DateCacheAdoptDefaultMixedTest),
    pub set_up: unsafe fn(*mut DateCacheAdoptDefaultMixedTest),
    pub tear_down: unsafe fn(*mut DateCacheAdoptDefaultMixedTest),
    pub test_body: unsafe fn(*mut DateCacheAdoptDefaultMixedTest),
    pub setup: unsafe fn(*mut DateCacheAdoptDefaultMixedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_VTABLE: rt::Const<(rt::VTable<DateCacheAdoptDefaultMixedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DateCacheAdoptDefaultMixedTestVtable {
            destroy: DateCacheAdoptDefaultMixedTest::destroy,
            delete: |p0| unsafe {
                DateCacheAdoptDefaultMixedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DateCacheAdoptDefaultMixedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
