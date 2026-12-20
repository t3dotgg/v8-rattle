// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/date/date-cache-unittest.cc

use crate::imports::{adoptDefault, createEnumeration, createTimeZone};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_fcd9_1fcd9, make_unique_T_712, unique_ptr_StringEnumeration, unique_ptr_ad48,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::common::unicode::strenum::StringEnumeration_vtable;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::date::date::DateCache;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

/// A recent time for the test.
/// 2019-05-08T04:16:04.845Z
pub const kStartTime: isize = 1557288964845;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptDefaultThread {
    pub base: Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptDefaultThread_vtable {
    pub destroy: unsafe fn(*mut AdoptDefaultThread),
    pub delete: unsafe fn(*mut AdoptDefaultThread),
    pub Run: unsafe fn(*mut AdoptDefaultThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut AdoptDefaultThread),
    pub Dispatch: unsafe fn(*mut AdoptDefaultThread),
}

impl rt::Destroy for AdoptDefaultThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdoptDefaultThread) { AdoptDefaultThread::dtor(this) }
}

pub static AdoptDefaultThread_VTABLE: rt::Const<(rt::VTable<AdoptDefaultThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdoptDefaultThread_vtable {
            destroy: AdoptDefaultThread::dtor,
            delete: |p0| unsafe {
                AdoptDefaultThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: AdoptDefaultThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl AdoptDefaultThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"AdoptDefault".as_ptr(), 0));
        (*this).base.vptr = &raw const AdoptDefaultThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::printf(c"AdoptDefaultThread Start\n".as_ptr(), rt::va!());
        let mut timezones = unique_ptr_StringEnumeration::new_165(createEnumeration());
        let _timezones = rt::guard(&raw mut timezones);
        let mut status = U_ZERO_ERROR;
        let this_1 = timezones.op_arrow();
        let timezone: *const UnicodeString =
            ((**(this_1 as *const *const StringEnumeration_vtable)).snext)(this_1, &raw mut status);
        adoptDefault(createTimeZone(timezone));
        rt::printf(c"AdoptDefaultThread End\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetLocalOffsetFromOSThread {
    pub base: Thread,
    pub utc_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetLocalOffsetFromOSThread_vtable {
    pub destroy: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub delete: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub Run: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut GetLocalOffsetFromOSThread),
    pub Dispatch: unsafe fn(*mut GetLocalOffsetFromOSThread),
}

impl rt::Destroy for GetLocalOffsetFromOSThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetLocalOffsetFromOSThread) { GetLocalOffsetFromOSThread::dtor(this) }
}

pub static GetLocalOffsetFromOSThread_VTABLE: rt::Const<(rt::VTable<GetLocalOffsetFromOSThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GetLocalOffsetFromOSThread_vtable {
            destroy: GetLocalOffsetFromOSThread::dtor,
            delete: |p0| unsafe {
                GetLocalOffsetFromOSThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: GetLocalOffsetFromOSThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl GetLocalOffsetFromOSThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, utc: bool) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"GetLocalOffsetFromOS".as_ptr(), 0));
        (*this).base.vptr = &raw const GetLocalOffsetFromOSThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).utc_ = utc;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::printf(c"GetLocalOffsetFromOSThread Start\n".as_ptr(), rt::va!());
        rt::local!(date_cache, DateCache);
        DateCache::ctor(date_cache);
        let _date_cache = rt::guard(date_cache);
        DateCache::GetLocalOffsetFromOS(date_cache, kStartTime, (*this).utc_);
        rt::printf(c"GetLocalOffsetFromOSThread End\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalTimezoneThread {
    pub base: Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalTimezoneThread_vtable {
    pub destroy: unsafe fn(*mut LocalTimezoneThread),
    pub delete: unsafe fn(*mut LocalTimezoneThread),
    pub Run: unsafe fn(*mut LocalTimezoneThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut LocalTimezoneThread),
    pub Dispatch: unsafe fn(*mut LocalTimezoneThread),
}

impl rt::Destroy for LocalTimezoneThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalTimezoneThread) { LocalTimezoneThread::dtor(this) }
}

pub static LocalTimezoneThread_VTABLE: rt::Const<(rt::VTable<LocalTimezoneThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalTimezoneThread_vtable {
            destroy: LocalTimezoneThread::dtor,
            delete: |p0| unsafe {
                LocalTimezoneThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LocalTimezoneThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl LocalTimezoneThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"LocalTimezone".as_ptr(), 0));
        (*this).base.vptr = &raw const LocalTimezoneThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::printf(c"LocalTimezoneThread Start\n".as_ptr(), rt::va!());
        rt::local!(date_cache, DateCache);
        DateCache::ctor(date_cache);
        let _date_cache = rt::guard(date_cache);
        DateCache::LocalTimezone(date_cache, kStartTime);
        rt::printf(c"LocalTimezoneThread End\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache_AdoptDefaultFirst_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache_AdoptDefaultFirst_Test_vtable {
    pub destroy: unsafe fn(*mut DateCache_AdoptDefaultFirst_Test),
    pub delete: unsafe fn(*mut DateCache_AdoptDefaultFirst_Test),
    pub SetUp: unsafe fn(*mut DateCache_AdoptDefaultFirst_Test),
    pub TearDown: unsafe fn(*mut DateCache_AdoptDefaultFirst_Test),
    pub TestBody: unsafe fn(*mut DateCache_AdoptDefaultFirst_Test),
    pub Setup: unsafe fn(*mut DateCache_AdoptDefaultFirst_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DateCache_AdoptDefaultFirst_Test_VTABLE: rt::Const<(rt::VTable<DateCache_AdoptDefaultFirst_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DateCache_AdoptDefaultFirst_Test_vtable {
            destroy: DateCache_AdoptDefaultFirst_Test::dtor,
            delete: |p0| unsafe {
                DateCache_AdoptDefaultFirst_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DateCache_AdoptDefaultFirst_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DateCache_AdoptDefaultFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DateCache_AdoptDefaultFirst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(t1, AdoptDefaultThread);
        AdoptDefaultThread::ctor(t1);
        let _t1 = rt::guard(t1);
        rt::local!(t2, GetLocalOffsetFromOSThread);
        GetLocalOffsetFromOSThread::ctor(t2, true);
        let _t2 = rt::guard(t2);
        rt::local!(t3, GetLocalOffsetFromOSThread);
        GetLocalOffsetFromOSThread::ctor(t3, false);
        let _t3 = rt::guard(t3);
        rt::local!(t4, LocalTimezoneThread);
        LocalTimezoneThread::ctor(t4);
        let _t4 = rt::guard(t4);
        // The AdoptDefaultFirst will always pass. Just a test to ensure
        // our testing code itself is correct.
        // We finish all the operation AdoptDefaultThread before
        // running all other thread so it won't show the problem of
        // AdoptDefault trashing newly create default.
        rt::check!(Thread::Start(t1 as *mut Thread), V8_Fatal, c"t1.Start()");
        Thread::Join(t1 as *mut Thread);
        rt::check!(Thread::Start(t2 as *mut Thread), V8_Fatal, c"t2.Start()");
        rt::check!(Thread::Start(t3 as *mut Thread), V8_Fatal, c"t3.Start()");
        rt::check!(Thread::Start(t4 as *mut Thread), V8_Fatal, c"t4.Start()");
        Thread::Join(t2 as *mut Thread);
        Thread::Join(t3 as *mut Thread);
        Thread::Join(t4 as *mut Thread);
    }
}

pub static DateCache_AdoptDefaultFirst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DateCache_AdoptDefaultFirst_Test_test_info_() {
    *DateCache_AdoptDefaultFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fcd9_1fcd9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DateCache".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AdoptDefaultFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                61,
            ),
            __Cr_unique_ptr_fcd9_1fcd9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DateCache_AdoptDefaultFirst_Test>>(TestFactoryImpl::<
                    DateCache_AdoptDefaultFirst_Test,
                >::internal_new_8e53d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateCache_AdoptDefaultFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache_AdoptDefaultMixed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateCache_AdoptDefaultMixed_Test_vtable {
    pub destroy: unsafe fn(*mut DateCache_AdoptDefaultMixed_Test),
    pub delete: unsafe fn(*mut DateCache_AdoptDefaultMixed_Test),
    pub SetUp: unsafe fn(*mut DateCache_AdoptDefaultMixed_Test),
    pub TearDown: unsafe fn(*mut DateCache_AdoptDefaultMixed_Test),
    pub TestBody: unsafe fn(*mut DateCache_AdoptDefaultMixed_Test),
    pub Setup: unsafe fn(*mut DateCache_AdoptDefaultMixed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DateCache_AdoptDefaultMixed_Test_VTABLE: rt::Const<(rt::VTable<DateCache_AdoptDefaultMixed_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DateCache_AdoptDefaultMixed_Test_vtable {
            destroy: DateCache_AdoptDefaultMixed_Test::dtor,
            delete: |p0| unsafe {
                DateCache_AdoptDefaultMixed_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DateCache_AdoptDefaultMixed_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DateCache_AdoptDefaultMixed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DateCache_AdoptDefaultMixed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(t1, AdoptDefaultThread);
        AdoptDefaultThread::ctor(t1);
        let _t1 = rt::guard(t1);
        rt::local!(t2, GetLocalOffsetFromOSThread);
        GetLocalOffsetFromOSThread::ctor(t2, true);
        let _t2 = rt::guard(t2);
        rt::local!(t3, GetLocalOffsetFromOSThread);
        GetLocalOffsetFromOSThread::ctor(t3, false);
        let _t3 = rt::guard(t3);
        rt::local!(t4, LocalTimezoneThread);
        LocalTimezoneThread::ctor(t4);
        let _t4 = rt::guard(t4);
        // The AdoptDefaultMixed run AdoptDefaultThread concurrently
        // with other thread so if the AdoptDefault is not thread safe
        // it will cause crash in other thread because the TimeZone
        // newly created by createDefault could be trashed by AdoptDefault
        // while a deleted DEFAULT_ZONE got cloned.
        rt::check!(Thread::Start(t1 as *mut Thread), V8_Fatal, c"t1.Start()");
        rt::check!(Thread::Start(t2 as *mut Thread), V8_Fatal, c"t2.Start()");
        rt::check!(Thread::Start(t3 as *mut Thread), V8_Fatal, c"t3.Start()");
        rt::check!(Thread::Start(t4 as *mut Thread), V8_Fatal, c"t4.Start()");
        Thread::Join(t1 as *mut Thread);
        Thread::Join(t2 as *mut Thread);
        Thread::Join(t3 as *mut Thread);
        Thread::Join(t4 as *mut Thread);
    }
}

pub static DateCache_AdoptDefaultMixed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DateCache_AdoptDefaultMixed_Test_test_info_() {
    *DateCache_AdoptDefaultMixed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DateCache".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AdoptDefaultMixed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/date/date-cache-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_ad48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DateCache_AdoptDefaultMixed_Test>>(TestFactoryImpl::<
                    DateCache_AdoptDefaultMixed_Test,
                >::internal_new_83d99(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DateCache_AdoptDefaultMixed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
