// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/date/date-cache-unittest.cc

use std::ptr;
use crate::imports::{adopt_default, create_enumeration, create_time_zone};
use crate::lib::memory::{
    UniquePtrDateCacheAdoptDefaultFirstTest, UniquePtrDateCacheAdoptDefaultMixedTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::strenum::{StringEnumeration, StringEnumerationVtable};
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::date::date::DateCache;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

/// A recent time for the test.
/// 2019-05-08T04:16:04.845Z
pub const START_TIME: isize = 1557288964845;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptDefaultThread {
    pub base: Thread,
}

rt::derives!(AdoptDefaultThread, base: Thread);

impl AdoptDefaultThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"AdoptDefault".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(ADOPT_DEFAULT_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::printf(c"AdoptDefaultThread Start\n".p(), rt::va!());
        rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, timezones = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(Ptr::new(create_enumeration())));
        let mut status = U_ZERO_ERROR;
        let object = timezones.arrow();
        let timezone =
            Ptr::new(((*object.cast::<Ptr<StringEnumerationVtable>>()).snext)(object.raw(), status.p().raw()));
        adopt_default(create_time_zone(timezone.raw()));
        rt::printf(c"AdoptDefaultThread End\n".p(), rt::va!());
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
    unsafe fn destroy(this: *mut AdoptDefaultThread) { AdoptDefaultThread::destroy(&*this) }
}

pub static ADOPT_DEFAULT_THREAD_VTABLE: rt::Const<(rt::VTable<AdoptDefaultThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AdoptDefaultThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetLocalOffsetFromOSThread {
    pub base: Thread,
    pub utc: bool,
}

rt::derives!(GetLocalOffsetFromOSThread, base: Thread);

impl GetLocalOffsetFromOSThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, utc: bool) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"GetLocalOffsetFromOS".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(GET_LOCAL_OFFSET_FROM_OS_THREAD_VTABLE));
        self.m().utc = utc;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::printf(c"GetLocalOffsetFromOSThread Start\n".p(), rt::va!());
        rt::object!(date_cache = DateCache::construct());
        date_cache.get_local_offset_from_os(START_TIME, self.utc);
        rt::printf(c"GetLocalOffsetFromOSThread End\n".p(), rt::va!());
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
    unsafe fn destroy(this: *mut GetLocalOffsetFromOSThread) { GetLocalOffsetFromOSThread::destroy(&*this) }
}

pub static GET_LOCAL_OFFSET_FROM_OS_THREAD_VTABLE: rt::Const<(rt::VTable<GetLocalOffsetFromOSThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GetLocalOffsetFromOSThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalTimezoneThread {
    pub base: Thread,
}

rt::derives!(LocalTimezoneThread, base: Thread);

impl LocalTimezoneThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"LocalTimezone".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(LOCAL_TIMEZONE_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::printf(c"LocalTimezoneThread Start\n".p(), rt::va!());
        rt::object!(date_cache = DateCache::construct());
        date_cache.local_timezone(START_TIME);
        rt::printf(c"LocalTimezoneThread End\n".p(), rt::va!());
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
    unsafe fn destroy(this: *mut LocalTimezoneThread) { LocalTimezoneThread::destroy(&*this) }
}

pub static LOCAL_TIMEZONE_THREAD_VTABLE: rt::Const<(rt::VTable<LocalTimezoneThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LocalTimezoneThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheAdoptDefaultFirstTest {
    pub base: Test,
}

rt::derives!(DateCacheAdoptDefaultFirstTest, base: Test);

impl DateCacheAdoptDefaultFirstTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t1 = AdoptDefaultThread::construct());
        rt::object!(t2 = GetLocalOffsetFromOSThread::construct(true));
        rt::object!(t3 = GetLocalOffsetFromOSThread::construct(false));
        rt::object!(t4 = LocalTimezoneThread::construct());
        // The AdoptDefaultFirst will always pass. Just a test to ensure
        // our testing code itself is correct.
        // We finish all the operation AdoptDefaultThread before
        // running all other thread so it won't show the problem of
        // AdoptDefault trashing newly create default.
        check!(t1.start(), c"t1.Start()");
        t1.join();
        check!(t2.start(), c"t2.Start()");
        check!(t3.start(), c"t3.Start()");
        check!(t4.start(), c"t4.Start()");
        t2.join();
        t3.join();
        t4.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DateCache".p(), rt::zeroed!(allocator<i8>))).0),
            c"AdoptDefaultFirst".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/date/date-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    61,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".p(),
                61,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".p(),
                61,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDateCacheAdoptDefaultFirstTest>(
                    TestFactoryImpl::<DateCacheAdoptDefaultFirstTest>::new_date_cache_adopt_default_first_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DateCacheAdoptDefaultFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DATE_CACHE_ADOPT_DEFAULT_FIRST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DateCacheAdoptDefaultFirstTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCacheAdoptDefaultMixedTest {
    pub base: Test,
}

rt::derives!(DateCacheAdoptDefaultMixedTest, base: Test);

impl DateCacheAdoptDefaultMixedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t1 = AdoptDefaultThread::construct());
        rt::object!(t2 = GetLocalOffsetFromOSThread::construct(true));
        rt::object!(t3 = GetLocalOffsetFromOSThread::construct(false));
        rt::object!(t4 = LocalTimezoneThread::construct());
        // The AdoptDefaultMixed run AdoptDefaultThread concurrently
        // with other thread so if the AdoptDefault is not thread safe
        // it will cause crash in other thread because the TimeZone
        // newly created by createDefault could be trashed by AdoptDefault
        // while a deleted DEFAULT_ZONE got cloned.
        check!(t1.start(), c"t1.Start()");
        check!(t2.start(), c"t2.Start()");
        check!(t3.start(), c"t3.Start()");
        check!(t4.start(), c"t4.Start()");
        t1.join();
        t2.join();
        t3.join();
        t4.join();
    }
}

pub static DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_date_cache_adopt_default_mixed_test_test_info() {
    *DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DateCache".p(), rt::zeroed!(allocator<i8>))).0),
            c"AdoptDefaultMixed".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/date/date-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    84,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".p(),
                84,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/date/date-cache-unittest.cc".p(),
                84,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDateCacheAdoptDefaultMixedTest>(
                    TestFactoryImpl::<DateCacheAdoptDefaultMixedTest>::new_date_cache_adopt_default_mixed_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DateCacheAdoptDefaultMixedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DATE_CACHE_ADOPT_DEFAULT_MIXED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: DateCacheAdoptDefaultMixedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
