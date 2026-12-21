// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/atomic-utils-unittest.cc

use std::ptr;
use crate::lib::atomic::{IsSufficientlyAligned, __atomic_ref_base};
use crate::lib::memory::{
    UniquePtrAsAtomic8CompareAndSwapConcurrentTest, UniquePtrAsAtomic8CompareAndSwapSequentialTest,
    UniquePtrAsAtomicWordRelaxedSetBitsByMaskSequentialTest, UniquePtrAsAtomicWordRelaxedSetBitsSequentialTest,
    UniquePtrAsAtomicWordReleaseSetBitsSequentialTest, UniquePtrAsAtomicWordSetBitsConcurrentTest,
    UniquePtrAtomicValueInitialTest, UniquePtrAtomicValueSetValueTest, UniquePtrAtomicValueWithVoidStarTest,
    UniquePtrRelaxedMemsetConstexprReplicatedWordTest, UniquePtrRelaxedMemsetVariousTypesAndAlignmentsTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::atomic_utils::{
    AsAtomic8, AsAtomicImplCastHelper, AsAtomicWord, AtomicValue, AtomicValueCastHelper, AtomicValueCastHelperPtr,
};
use crate::src::base::logging::check;
use crate::src::base::memcopy::{ReplicateValueWord, Store, relaxed_memset};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::test_::unittests::copies::src::base::memcopy;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperEq, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

impl TestFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: isize) -> Self {
        if number < Self::A as isize || number > Self::C as isize {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i64)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestFlag {
    A,
    B,
    C,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueInitialTest {
    pub base: Test,
}

rt::derives!(AtomicValueInitialTest, base: Test);

impl AtomicValueInitialTest {
    pub unsafe fn test_body(&self) {
        let a = AtomicValue::new::<AtomicValueCastHelper<TestFlag>>(TestFlag::A);
        expect_eq_2!(
            Ptr::to(&mut TestFlag::A),
            Ptr::to(&mut a.value_2()),
            TestFlag,
            TestFlag,
            c"TestFlag::kA",
            c"a.Value()",
            c"../../test/unittests/base/atomic-utils-unittest.cc",
            24
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtomicValue".p(), rt::zeroed!(allocator<i8>))).0),
            c"Initial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    22,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                22,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                22,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicValueInitialTest>(TestFactoryImpl::<
                    AtomicValueInitialTest,
                >::new_atomic_value_initial_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicValueInitialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_VALUE_INITIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueInitialTestVtable {
    pub destroy: unsafe fn(*mut AtomicValueInitialTest),
    pub delete: unsafe fn(*mut AtomicValueInitialTest),
    pub set_up: unsafe fn(*mut AtomicValueInitialTest),
    pub tear_down: unsafe fn(*mut AtomicValueInitialTest),
    pub test_body: unsafe fn(*mut AtomicValueInitialTest),
    pub setup: unsafe fn(*mut AtomicValueInitialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_VALUE_INITIAL_TEST_VTABLE: rt::Const<(rt::VTable<AtomicValueInitialTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicValueInitialTestVtable {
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
pub struct AtomicValueSetValueTest {
    pub base: Test,
}

rt::derives!(AtomicValueSetValueTest, base: Test);

impl AtomicValueSetValueTest {
    pub unsafe fn test_body(&self) {
        let a = AtomicValue::new::<AtomicValueCastHelper<TestFlag>>(TestFlag::B);
        a.set_value::<AtomicValueCastHelper<TestFlag>>(TestFlag::C);
        expect_eq_2!(
            Ptr::to(&mut TestFlag::C),
            Ptr::to(&mut a.value_2()),
            TestFlag,
            TestFlag,
            c"TestFlag::kC",
            c"a.Value()",
            c"../../test/unittests/base/atomic-utils-unittest.cc",
            30
        );
    }
}

pub static ATOMIC_VALUE_SET_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomic_value_set_value_test_test_info() {
    *ATOMIC_VALUE_SET_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtomicValue".p(), rt::zeroed!(allocator<i8>))).0),
            c"SetValue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    27,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                27,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicValueSetValueTest>(TestFactoryImpl::<
                    AtomicValueSetValueTest,
                >::new_atomic_value_set_value_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicValueSetValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_VALUE_SET_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueSetValueTestVtable {
    pub destroy: unsafe fn(*mut AtomicValueSetValueTest),
    pub delete: unsafe fn(*mut AtomicValueSetValueTest),
    pub set_up: unsafe fn(*mut AtomicValueSetValueTest),
    pub tear_down: unsafe fn(*mut AtomicValueSetValueTest),
    pub test_body: unsafe fn(*mut AtomicValueSetValueTest),
    pub setup: unsafe fn(*mut AtomicValueSetValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_VALUE_SET_VALUE_TEST_VTABLE: rt::Const<(rt::VTable<AtomicValueSetValueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicValueSetValueTestVtable {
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
pub struct AtomicValueWithVoidStarTest {
    pub base: Test,
}

rt::derives!(AtomicValueWithVoidStarTest, base: Test);

impl AtomicValueWithVoidStarTest {
    pub unsafe fn test_body(&self) {
        let mut a = AtomicValue::<Ptr<rt::c_void>>::new::<AtomicValueCastHelperPtr<Ptr<rt::c_void>>>(Ptr::null());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid_void(c"nullptr".p(), c"a.Value()".p(), Ptr::null(), a.value()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                        37,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        a.set_value::<AtomicValueCastHelperPtr<Ptr<rt::c_void>>>(a.p().cast());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<AtomicValue<Ptr<rt::c_void>>>(c"&a".p(), c"a.Value()".p(), Ptr::to(&mut a.p()), Ptr::to(&mut a.value())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                    39,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ATOMIC_VALUE_WITH_VOID_STAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomic_value_with_void_star_test_test_info() {
    *ATOMIC_VALUE_WITH_VOID_STAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtomicValue".p(), rt::zeroed!(allocator<i8>))).0),
            c"WithVoidStar".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicValueWithVoidStarTest>(
                    TestFactoryImpl::<AtomicValueWithVoidStarTest>::new_atomic_value_with_void_star_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicValueWithVoidStarTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_VALUE_WITH_VOID_STAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValueWithVoidStarTestVtable {
    pub destroy: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub delete: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub set_up: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub tear_down: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub test_body: unsafe fn(*mut AtomicValueWithVoidStarTest),
    pub setup: unsafe fn(*mut AtomicValueWithVoidStarTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_VALUE_WITH_VOID_STAR_TEST_VTABLE: rt::Const<(rt::VTable<AtomicValueWithVoidStarTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicValueWithVoidStarTestVtable {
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
pub struct AsAtomic8CompareAndSwapSequentialTest {
    pub base: Test,
}

rt::derives!(AsAtomic8CompareAndSwapSequentialTest, base: Test);

impl AsAtomic8CompareAndSwapSequentialTest {
    pub unsafe fn test_body(&self) {
        rt::local!(bytes, [u8; 8]);
        for i in 0..8i32 {
            *bytes.cast::<u8>().offset(i as isize).m() = (0xF0 + i) as u8;
        }
        for i in 0..8i32 {
            expect_eq_2!(
                Ptr::to(&mut (0xF0 + i)),
                Ptr::to(&mut AsAtomic8::release_compare_and_swap::<_, AsAtomicImplCastHelper<i8, u8>>(
                    bytes.cast::<u8>().offset(i as isize),
                    i as u8,
                    (0xF7 + i) as u8
                )),
                i32,
                u8,
                c"0xF0 + i",
                c"AsAtomic8::Release_CompareAndSwap(&bytes[i], i, 0xF7 + i)",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                49
            );
        }
        for i in 0..8i32 {
            expect_eq_2!(
                Ptr::to(&mut (0xF0 + i)),
                Ptr::to(&mut AsAtomic8::release_compare_and_swap::<_, AsAtomicImplCastHelper<i8, u8>>(
                    bytes.cast::<u8>().offset(i as isize),
                    (0xF0 + i) as u8,
                    (0xF7 + i) as u8
                )),
                i32,
                u8,
                c"0xF0 + i",
                c"AsAtomic8::Release_CompareAndSwap(&bytes[i], 0xF0 + i, 0xF7 + i)",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                53
            );
        }
        for i in 0..8i32 {
            expect_eq_2!(
                Ptr::to(&mut (0xF7 + i)),
                bytes.cast::<u8>().offset(i as isize),
                i32,
                u8,
                c"0xF7 + i",
                c"bytes[i]",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                56
            );
        }
    }
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_as_atomic8_compare_and_swap_sequential_test_test_info() {
    *AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AsAtomic8".p(), rt::zeroed!(allocator<i8>))).0), c"CompareAndSwap_Sequential".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 42)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 42), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 42), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAsAtomic8CompareAndSwapSequentialTest>(TestFactoryImpl::<AsAtomic8CompareAndSwapSequentialTest>::new_as_atomic8_compare_and_swap_sequential_test())).0).release().cast())
    };
}

impl AsAtomic8CompareAndSwapSequentialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8CompareAndSwapSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub delete: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest),
    pub setup: unsafe fn(*mut AsAtomic8CompareAndSwapSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomic8CompareAndSwapSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsAtomic8CompareAndSwapSequentialTestVtable {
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
pub struct ByteIncrementingThread {
    pub base: Thread,
    pub byte_addr: Ptr<u8>,
    pub increments: i32,
}

rt::derives!(ByteIncrementingThread, base: Thread);

impl ByteIncrementingThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ByteIncrementingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BYTE_INCREMENTING_THREAD_VTABLE));
        self.m().byte_addr = Ptr::null();
        self.m().increments = 0;
    }

    #[inline]
    pub unsafe fn initialize(&self, byte_addr: Ptr<u8>, increments: i32) {
        self.m().byte_addr = byte_addr;
        self.m().increments = increments;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut i: i32 = 0;
        while i < self.increments {
            self.increment();
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn increment(&self) {
        let mut byte: u8 = 0;
        loop {
            byte = AsAtomic8::relaxed_load_u8(self.byte_addr);
            if AsAtomic8::release_compare_and_swap::<_, AsAtomicImplCastHelper<i8, u8>>(
                self.byte_addr,
                byte,
                byte.wrapping_add(1),
            ) == byte
            {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteIncrementingThreadVtable {
    pub destroy: unsafe fn(*mut ByteIncrementingThread),
    pub delete: unsafe fn(*mut ByteIncrementingThread),
    pub run: unsafe fn(*mut ByteIncrementingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ByteIncrementingThread),
    pub dispatch: unsafe fn(*mut ByteIncrementingThread),
}

impl rt::Destroy for ByteIncrementingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ByteIncrementingThread) { ByteIncrementingThread::destroy(&*this) }
}

pub static BYTE_INCREMENTING_THREAD_VTABLE: rt::Const<(rt::VTable<ByteIncrementingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ByteIncrementingThreadVtable {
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
pub struct AsAtomic8CompareAndSwapConcurrentTest {
    pub base: Test,
}

rt::derives!(AsAtomic8CompareAndSwapConcurrentTest, base: Test);

impl AsAtomic8CompareAndSwapConcurrentTest {
    pub unsafe fn test_body(&self) {
        let increments: i32 = 10;
        let byte_count: i32 = 8;
        rt::local!(bytes, [u8; 8]);
        let threads_per_byte: i32 = 4;
        let thread_count = byte_count * threads_per_byte;
        rt::local!(threads, [ByteIncrementingThread; 32]);
        rt::construct_array(threads.cast::<ByteIncrementingThread>(), rt::len(threads), |e_1| e_1.construct());
        let _threads = rt::guard(threads);
        for i in 0..byte_count {
            AsAtomic8::relaxed_store::<_, AsAtomicImplCastHelper<i8, u8>>(
                bytes.cast::<u8>().offset(i as isize),
                i as u8,
            );
            for j in 0..threads_per_byte {
                threads
                    .cast::<ByteIncrementingThread>()
                    .offset((i * threads_per_byte + j) as isize)
                    .initialize(bytes.cast::<u8>().offset(i as isize), increments);
            }
        }
        for i in 0..thread_count {
            check!(threads.cast::<ByteIncrementingThread>().offset(i as isize).start(), c"threads[i].Start()");
        }
        for i in 0..thread_count {
            threads.cast::<ByteIncrementingThread>().offset(i as isize).join();
        }
        for i in 0..byte_count {
            expect_eq_2!(
                Ptr::to(&mut (i + increments * threads_per_byte)),
                Ptr::to(&mut AsAtomic8::relaxed_load_u8(bytes.cast::<u8>().offset(i as isize))),
                i32,
                u8,
                c"i + kIncrements * kThreadsPerByte",
                c"AsAtomic8::Relaxed_Load(&bytes[i])",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                119
            );
        }
    }
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_as_atomic8_compare_and_swap_concurrent_test_test_info() {
    *AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AsAtomic8".p(), rt::zeroed!(allocator<i8>))).0), c"CompareAndSwap_Concurrent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 95), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAsAtomic8CompareAndSwapConcurrentTest>(TestFactoryImpl::<AsAtomic8CompareAndSwapConcurrentTest>::new_as_atomic8_compare_and_swap_concurrent_test())).0).release().cast())
    };
}

impl AsAtomic8CompareAndSwapConcurrentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8CompareAndSwapConcurrentTestVtable {
    pub destroy: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub delete: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub set_up: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub tear_down: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub test_body: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest),
    pub setup: unsafe fn(*mut AsAtomic8CompareAndSwapConcurrentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC8_COMPARE_AND_SWAP_CONCURRENT_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomic8CompareAndSwapConcurrentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsAtomic8CompareAndSwapConcurrentTestVtable {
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
pub struct AsAtomicWordRelaxedSetBitsSequentialTest {
    pub base: Test,
}

rt::derives!(AsAtomicWordRelaxedSetBitsSequentialTest, base: Test);

impl AsAtomicWordRelaxedSetBitsSequentialTest {
    pub unsafe fn test_body(&self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            expect_eq_2!(
                Ptr::to(&mut 0xF0),
                Ptr::to(&mut ((word >> (i * 8)) & 0xFF)),
                u32,
                usize,
                c"0xF0u",
                c"(word >> (i * 8) & 0xFFu)",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                131
            );
        }
        // Set the i-th byte value to i.
        let mut mask: usize = 0xFF;
        for i in 0..size_of::<usize>() as u32 {
            let byte = (i as usize) << (i * 8);
            AsAtomicWord::relaxed_set_bits_with_mask(word.p(), byte, mask);
            mask <<= 8;
        }
        let mut i: u32 = 0;
        while (i as usize) < size_of::<usize>() {
            {
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut (word.wrapping_shr(i.wrapping_mul(8)) & 0xFF)),
                    u32,
                    usize,
                    c"i",
                    c"(word >> (i * 8) & 0xFFu)",
                    c"../../test/unittests/base/atomic-utils-unittest.cc",
                    141
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_relaxed_set_bits_sequential_test_test_info() {
    *AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AsAtomicWord".p(), rt::zeroed!(allocator<i8>))).0), c"Relaxed_SetBits_Sequential".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 123), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAsAtomicWordRelaxedSetBitsSequentialTest>(TestFactoryImpl::<AsAtomicWordRelaxedSetBitsSequentialTest>::new_as_atomic_word_relaxed_set_bits_sequential_test())).0).release().cast())
    };
}

impl AsAtomicWordRelaxedSetBitsSequentialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordRelaxedSetBitsSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub delete: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest),
    pub setup: unsafe fn(*mut AsAtomicWordRelaxedSetBitsSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordRelaxedSetBitsSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsAtomicWordRelaxedSetBitsSequentialTestVtable {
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
pub struct AsAtomicWordRelaxedSetBitsByMaskSequentialTest {
    pub base: Test,
}

rt::derives!(AsAtomicWordRelaxedSetBitsByMaskSequentialTest, base: Test);

impl AsAtomicWordRelaxedSetBitsByMaskSequentialTest {
    pub unsafe fn test_body(&self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            expect_eq_2!(
                Ptr::to(&mut 0xF0),
                Ptr::to(&mut ((word >> (i * 8)) & 0xFF)),
                u32,
                usize,
                c"0xF0u",
                c"(word >> (i * 8) & 0xFFu)",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                153
            );
        }
        // Set the i-th byte value to 0XF1.
        let mut mask: usize = 1;
        for _ in 0..size_of::<usize>() as u32 {
            AsAtomicWord::relaxed_set_bits(word.p(), mask);
            mask <<= 8;
        }
        for i in 0..size_of::<usize>() as u32 {
            expect_eq_2!(
                Ptr::to(&mut 0xF1),
                Ptr::to(&mut ((word >> (i * 8)) & 0xFF)),
                u32,
                usize,
                c"0xF1u",
                c"(word >> (i * 8) & 0xFFu)",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                162
            );
        }
    }
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_relaxed_set_bits_by_mask_sequential_test_test_info() {
    *AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AsAtomicWord".p(), rt::zeroed!(allocator<i8>))).0), c"Relaxed_SetBitsByMask_Sequential".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 145), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAsAtomicWordRelaxedSetBitsByMaskSequentialTest>(TestFactoryImpl::<AsAtomicWordRelaxedSetBitsByMaskSequentialTest>::new_as_atomic_word_relaxed_set_bits_by_mask_sequential_test())).0).release().cast())
    };
}

impl AsAtomicWordRelaxedSetBitsByMaskSequentialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordRelaxedSetBitsByMaskSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub delete: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest),
    pub setup: unsafe fn(*mut AsAtomicWordRelaxedSetBitsByMaskSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_RELAXED_SET_BITS_BY_MASK_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordRelaxedSetBitsByMaskSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsAtomicWordRelaxedSetBitsByMaskSequentialTestVtable {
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
pub struct AsAtomicWordReleaseSetBitsSequentialTest {
    pub base: Test,
}

rt::derives!(AsAtomicWordReleaseSetBitsSequentialTest, base: Test);

impl AsAtomicWordReleaseSetBitsSequentialTest {
    pub unsafe fn test_body(&self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            expect_eq_2!(
                Ptr::to(&mut 0xF0),
                Ptr::to(&mut ((word >> (i * 8)) & 0xFF)),
                u32,
                usize,
                c"0xF0u",
                c"(word >> (i * 8) & 0xFFu)",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                174
            );
        }
        // Set the i-th byte value to i.
        let mut mask: usize = 0xFF;
        for i in 0..size_of::<usize>() as u32 {
            let byte = (i as usize) << (i * 8);
            AsAtomicWord::release_set_bits(word.p(), byte, mask);
            mask <<= 8;
        }
        let mut i: u32 = 0;
        while (i as usize) < size_of::<usize>() {
            {
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut (word.wrapping_shr(i.wrapping_mul(8)) & 0xFF)),
                    u32,
                    usize,
                    c"i",
                    c"(word >> (i * 8) & 0xFFu)",
                    c"../../test/unittests/base/atomic-utils-unittest.cc",
                    184
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_release_set_bits_sequential_test_test_info() {
    *AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AsAtomicWord".p(), rt::zeroed!(allocator<i8>))).0), c"Release_SetBits_Sequential".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 166)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 166), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 166), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAsAtomicWordReleaseSetBitsSequentialTest>(TestFactoryImpl::<AsAtomicWordReleaseSetBitsSequentialTest>::new_as_atomic_word_release_set_bits_sequential_test())).0).release().cast())
    };
}

impl AsAtomicWordReleaseSetBitsSequentialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordReleaseSetBitsSequentialTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub delete: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub set_up: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub test_body: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest),
    pub setup: unsafe fn(*mut AsAtomicWordReleaseSetBitsSequentialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_RELEASE_SET_BITS_SEQUENTIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordReleaseSetBitsSequentialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsAtomicWordReleaseSetBitsSequentialTestVtable {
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
pub struct BitSettingThread {
    pub base: Thread,
    pub word_addr: Ptr<usize>,
    pub bit_index: i32,
}

rt::derives!(BitSettingThread, base: Thread);

impl BitSettingThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"BitSettingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BIT_SETTING_THREAD_VTABLE));
        self.m().word_addr = Ptr::null();
        self.m().bit_index = 0;
    }

    #[inline]
    pub unsafe fn initialize(&self, word_addr: Ptr<usize>, bit_index: i32) {
        self.m().word_addr = word_addr;
        self.m().bit_index = bit_index;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut bit: usize = 1;
        bit = bit.wrapping_shl(self.bit_index as u32);
        AsAtomicWord::relaxed_set_bits_with_mask(self.word_addr, bit, bit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSettingThreadVtable {
    pub destroy: unsafe fn(*mut BitSettingThread),
    pub delete: unsafe fn(*mut BitSettingThread),
    pub run: unsafe fn(*mut BitSettingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut BitSettingThread),
    pub dispatch: unsafe fn(*mut BitSettingThread),
}

impl rt::Destroy for BitSettingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitSettingThread) { BitSettingThread::destroy(&*this) }
}

pub static BIT_SETTING_THREAD_VTABLE: rt::Const<(rt::VTable<BitSettingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitSettingThreadVtable {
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
pub struct AsAtomicWordSetBitsConcurrentTest {
    pub base: Test,
}

rt::derives!(AsAtomicWordSetBitsConcurrentTest, base: Test);

impl AsAtomicWordSetBitsConcurrentTest {
    pub unsafe fn test_body(&self) {
        let bit_count = (size_of::<usize>() * 8) as i32;
        let thread_count = bit_count / 2;
        rt::local!(threads, [BitSettingThread; 32]);
        rt::construct_array(threads.cast::<BitSettingThread>(), rt::len(threads), |e_1| e_1.construct());
        let _threads = rt::guard(threads);
        let mut word: usize = 0;
        AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(word.p(), 0);
        for i in 0..thread_count {
            // Thread i sets bit number i * 2.
            threads.cast::<BitSettingThread>().offset(i as isize).initialize(word.p(), i * 2);
        }
        for i in 0..thread_count {
            check!(threads.cast::<BitSettingThread>().offset(i as isize).start(), c"threads[i].Start()");
        }
        for i in 0..thread_count {
            threads.cast::<BitSettingThread>().offset(i as isize).join();
        }
        let mut actual_word = AsAtomicWord::relaxed_load_usize(word.p());
        for i in 0..bit_count {
            // Every second bit must be set.
            let expected = (i % 2 == 0) as usize;
            expect_eq!(
                expected.p(),
                Ptr::to(&mut (actual_word & 1)),
                usize,
                usize,
                c"expected",
                c"actual_word & 1u",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                236
            );
            actual_word >>= 1;
        }
    }
}

pub static AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_as_atomic_word_set_bits_concurrent_test_test_info() {
    *AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AsAtomicWord".p(), rt::zeroed!(allocator<i8>))).0),
            c"SetBits_Concurrent".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    215,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                215,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                215,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAsAtomicWordSetBitsConcurrentTest>(
                    TestFactoryImpl::<AsAtomicWordSetBitsConcurrentTest>::new_as_atomic_word_set_bits_concurrent_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AsAtomicWordSetBitsConcurrentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWordSetBitsConcurrentTestVtable {
    pub destroy: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub delete: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub set_up: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub tear_down: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub test_body: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest),
    pub setup: unsafe fn(*mut AsAtomicWordSetBitsConcurrentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static AS_ATOMIC_WORD_SET_BITS_CONCURRENT_TEST_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWordSetBitsConcurrentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AsAtomicWordSetBitsConcurrentTestVtable {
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

pub unsafe fn test_relaxed_memset_helper<T: Copy, const N: usize>(value: T, sentinel: T)
where
    __atomic_ref_base<T>: Store<T>,
    *mut T: IsSufficientlyAligned<N>,
    T: ReplicateValueWord,
    Ptr<AssertionResult>: CmpHelperEq<T, T, ()>,
{
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[T; 64]>);
                for i in 0..buffer_size {
                    *(*buffer).0.p().cast::<T>().offset(i as isize).m() = sentinel;
                }
                relaxed_memset::<_, N>((*buffer).0.p().cast::<T>().offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<T, T, ()>(c"value".p(), c"buffer[i]".p(), value.p(), (*buffer).0.p().cast::<T>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    254,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    } else {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<T, T, ()>(c"sentinel".p(), c"buffer[i]".p(), sentinel.p(), (*buffer).0.p().cast::<T>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    257,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn test_relaxed_memset_helper_i8(value: i8, sentinel: i8) {
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[i8; 64]>);
                for i in 0..buffer_size {
                    *(*buffer).0.p().cast::<i8>().offset(i as isize).m() = sentinel;
                }
                relaxed_memset((*buffer).0.p().cast::<i8>().offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"value".p(), c"buffer[i]".p(), value.p(), (*buffer).0.p().cast::<i8>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    254,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    } else {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i8(c"sentinel".p(), c"buffer[i]".p(), sentinel.p(), (*buffer).0.p().cast::<i8>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    257,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn test_relaxed_memset_helper_u32(value: u32, sentinel: u32) {
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[u32; 64]>);
                for i in 0..buffer_size {
                    *(*buffer).0.p().cast::<u32>().offset(i as isize).m() = sentinel;
                }
                relaxed_memset((*buffer).0.p().cast::<u32>().offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"value".p(), c"buffer[i]".p(), value.p(), (*buffer).0.p().cast::<u32>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    254,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    } else {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"sentinel".p(), c"buffer[i]".p(), sentinel.p(), (*buffer).0.p().cast::<u32>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    257,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn test_relaxed_memset_helper_usize(value: usize, sentinel: usize) {
    let buffer_size: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > buffer_size {
                    break 'next;
                }
                rt::local!(buffer, [usize; 64]);
                for i in 0..buffer_size {
                    *buffer.cast::<usize>().offset(i as isize).m() = sentinel;
                }
                memcopy::relaxed_memset(buffer.cast::<usize>().offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < buffer_size {
                    if i >= offset && i < offset.wrapping_add(count) {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"value".p(), c"buffer[i]".p(), value.p(), buffer.cast::<usize>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    254,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    } else {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<usize, usize, ()>(c"sentinel".p(), c"buffer[i]".p(), sentinel.p(), buffer.cast::<usize>().offset(i as isize)));
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            let a = t
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b"offset=\0")))
                                .shl(offset)
                                .shl_i8_array::<8>(Ptr::new(rt::literal(b" count=\0")))
                                .shl(count)
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" i=\0")))
                                .shl(i);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/base/atomic-utils-unittest.cc".p(),
                                    257,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetVariousTypesAndAlignmentsTest {
    pub base: Test,
}

rt::derives!(RelaxedMemsetVariousTypesAndAlignmentsTest, base: Test);

impl RelaxedMemsetVariousTypesAndAlignmentsTest {
    pub unsafe fn test_body(&self) {
        test_relaxed_memset_helper::<u8, _>(0xAB, 0x12);
        test_relaxed_memset_helper::<u16, _>(0xABCD, 0x1234);
        test_relaxed_memset_helper_u32(0xABCDEF01, 0x12345678);
        test_relaxed_memset_helper_usize(0xABCDEF0123456789, 0x1111222233334444);
        test_relaxed_memset_helper_i8(-1, 0);
        test_relaxed_memset_helper::<_, 4>(-123456, 789);
    }
}

pub static RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_relaxed_memset_various_types_and_alignments_test_test_info() {
    *RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RelaxedMemset".p(), rt::zeroed!(allocator<i8>))).0), c"VariousTypesAndAlignments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 265)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 265), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 265), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRelaxedMemsetVariousTypesAndAlignmentsTest>(TestFactoryImpl::<RelaxedMemsetVariousTypesAndAlignmentsTest>::new_relaxed_memset_various_types_and_alignments_test())).0).release().cast())
    };
}

impl RelaxedMemsetVariousTypesAndAlignmentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetVariousTypesAndAlignmentsTestVtable {
    pub destroy: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub delete: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub set_up: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub tear_down: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub test_body: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest),
    pub setup: unsafe fn(*mut RelaxedMemsetVariousTypesAndAlignmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RELAXED_MEMSET_VARIOUS_TYPES_AND_ALIGNMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RelaxedMemsetVariousTypesAndAlignmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RelaxedMemsetVariousTypesAndAlignmentsTestVtable {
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
pub struct RelaxedMemsetConstexprReplicatedWordTest {
    pub base: Test,
}

rt::derives!(RelaxedMemsetConstexprReplicatedWordTest, base: Test);

impl RelaxedMemsetConstexprReplicatedWordTest {
    pub unsafe fn test_body(&self) {
        let buffer_size: i32 = 32;
        rt::local!(buffer, rt::Align8<[u8; 32]>);
        for i in 0..buffer_size {
            *(*buffer).0.p().cast::<u8>().offset(i as isize).m() = 0xFF;
        }
        relaxed_memset((*buffer).0[1].p(), 0x42, 15);
        expect_eq!(
            Ptr::to(&mut 0xFF),
            (*buffer).0[0].p(),
            i32,
            u8,
            c"0xFF",
            c"buffer[0]",
            c"../../test/unittests/base/atomic-utils-unittest.cc",
            297
        );
        for i in 1..16i32 {
            expect_eq_2!(
                Ptr::to(&mut 0x42),
                (*buffer).0.p().cast::<u8>().offset(i as isize),
                i32,
                u8,
                c"0x42",
                c"buffer[i]",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                299
            );
        }
        for i in 16..buffer_size {
            expect_eq_2!(
                Ptr::to(&mut 0xFF),
                (*buffer).0.p().cast::<u8>().offset(i as isize),
                i32,
                u8,
                c"0xFF",
                c"buffer[i]",
                c"../../test/unittests/base/atomic-utils-unittest.cc",
                302
            );
        }
    }
}

pub static RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_relaxed_memset_constexpr_replicated_word_test_test_info() {
    *RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RelaxedMemset".p(), rt::zeroed!(allocator<i8>))).0), c"ConstexprReplicatedWord".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 275)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 275), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/atomic-utils-unittest.cc".p(), 275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRelaxedMemsetConstexprReplicatedWordTest>(TestFactoryImpl::<RelaxedMemsetConstexprReplicatedWordTest>::new_relaxed_memset_constexpr_replicated_word_test())).0).release().cast())
    };
}

impl RelaxedMemsetConstexprReplicatedWordTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemsetConstexprReplicatedWordTestVtable {
    pub destroy: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub delete: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub set_up: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub tear_down: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub test_body: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest),
    pub setup: unsafe fn(*mut RelaxedMemsetConstexprReplicatedWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RELAXED_MEMSET_CONSTEXPR_REPLICATED_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RelaxedMemsetConstexprReplicatedWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RelaxedMemsetConstexprReplicatedWordTestVtable {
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
