// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::equal_to;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrHashingTestBitEqualToDoubleTest, UniquePtrHashingTestBitEqualToFloatTest,
    UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest,
    UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest, UniquePtrHashingTestHashBoolTest,
    UniquePtrHashingTestHashDoubleZeroTest, UniquePtrHashingTestHashFloatZeroTest,
    UniquePtrHashingTestHashUsesArgumentDependentLookupTest, allocator, make_unique,
};
use crate::lib::ostream::ostream;
use crate::lib::set::{
    SetF32, SetF64, SetI16, SetI32AllocatorI32, SetI64, SetI8, SetIsize, SetU16, SetU32Allocator, SetU64, SetU8,
    SetUsizeAllocator,
};
use crate::lib::span::{span, span_2};
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::vector::vector;
use crate::src::base::hashing::{
    AddRange, BitEqualToF32, BitEqualToF64, BitEqualToI16, BitEqualToI32, BitEqualToI64, BitEqualToI8, BitEqualToIsize,
    BitEqualToU16, BitEqualToU32, BitEqualToU64, BitEqualToU8, BitEqualToUsize, BitHashF32, BitHashF64, BitHashI16,
    BitHashI32, BitHashI64, BitHashI8, BitHashIsize, BitHashU16, BitHashU32, BitHashU64, BitHashU8, BitHashUsize,
    HashValueWithId, HashValueWithValue, Hasher, hash, hash_combine_i32_i32, hash_range, hash_value_array,
    hash_value_f32, hash_value_f64, hash_value_i16, hash_value_i32, hash_value_i64, hash_value_i8, hash_value_isize,
    hash_value_span, hash_value_span_18446744073709551615, hash_value_u16, hash_value_u32, hash_value_u64,
    hash_value_u8, hash_value_usize,
};
use crate::src::base::logging::Shl;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::operator::Call;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::src::base::hashing;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_le_2, expect_ne_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    assert_pred2_helper_f32, assert_pred2_helper_f64, assert_pred2_helper_i8, assert_pred2_helper_u8, expect_pred2,
    expect_pred2_2, expect_pred2_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct, Construct_2, Construct_3, Construct_4, Construct_5, Construct_6, Construct_7, Construct_8,
    SuiteApiResolver, TestFactoryImpl, TypeParameterizedTest, generate_names_i8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16F32, TypesI64F32, TypesI8F32, TypesIsizeI64F32, TypesU16F32, TypesU32I64F32, TypesU64F32, TypesU8F32,
    TypesUsizeI64F32,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashBoolTest {
    pub base: Test,
}

rt::derives!(HashingTestHashBoolTest, base: Test);

impl HashingTestHashBoolTest {
    pub unsafe fn test_body(&self) {
        let h = rt::room!(hash<bool>);
        let h1 = rt::room!(hash<bool>);
        let h2 = rt::room!(hash<bool>);
        expect_eq!(
            Ptr::to(&mut h1.call(true)),
            Ptr::to(&mut h2.call(true)),
            usize,
            usize,
            c"h1(true)",
            c"h2(true)",
            c"../../test/unittests/base/hashing-unittest.cc",
            18
        );
        expect_eq!(
            Ptr::to(&mut h1.call(false)),
            Ptr::to(&mut h2.call(false)),
            usize,
            usize,
            c"h1(false)",
            c"h2(false)",
            c"../../test/unittests/base/hashing-unittest.cc",
            19
        );
        expect_ne_5!(
            Ptr::to(&mut h.call(true)),
            Ptr::to(&mut h.call(false)),
            c"h(true)",
            c"h(false)",
            c"../../test/unittests/base/hashing-unittest.cc",
            20
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashBool".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    16,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                16,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                16,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashBoolTest>(TestFactoryImpl::<
                    HashingTestHashBoolTest,
                >::new_hashing_test_hash_bool_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashingTestHashBoolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_BOOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashBoolTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashBoolTest),
    pub delete: unsafe fn(*mut HashingTestHashBoolTest),
    pub set_up: unsafe fn(*mut HashingTestHashBoolTest),
    pub tear_down: unsafe fn(*mut HashingTestHashBoolTest),
    pub test_body: unsafe fn(*mut HashingTestHashBoolTest),
    pub setup: unsafe fn(*mut HashingTestHashBoolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_HASH_BOOL_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashBoolTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashBoolTestVtable {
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
pub struct HashingTestHashFloatZeroTest {
    pub base: Test,
}

rt::derives!(HashingTestHashFloatZeroTest, base: Test);

impl HashingTestHashFloatZeroTest {
    pub unsafe fn test_body(&self) {
        let h = rt::room!(hash<f32>);
        expect_eq_2!(
            Ptr::to(&mut h.call(0.0)),
            Ptr::to(&mut h.call(-0.0)),
            usize,
            usize,
            c"h(0.0f)",
            c"h(-0.0f)",
            c"../../test/unittests/base/hashing-unittest.cc",
            25
        );
    }
}

pub static HASHING_TEST_HASH_FLOAT_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_hash_float_zero_test_test_info() {
    *HASHING_TEST_HASH_FLOAT_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashFloatZero".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    23,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                23,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashFloatZeroTest>(
                    TestFactoryImpl::<HashingTestHashFloatZeroTest>::new_hashing_test_hash_float_zero_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashingTestHashFloatZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashFloatZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub delete: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub set_up: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub test_body: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub setup: unsafe fn(*mut HashingTestHashFloatZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashFloatZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashFloatZeroTestVtable {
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
pub struct HashingTestHashDoubleZeroTest {
    pub base: Test,
}

rt::derives!(HashingTestHashDoubleZeroTest, base: Test);

impl HashingTestHashDoubleZeroTest {
    pub unsafe fn test_body(&self) {
        let h = rt::room!(hash<f64>);
        expect_eq_2!(
            Ptr::to(&mut h.call(0.0)),
            Ptr::to(&mut h.call(-0.0)),
            usize,
            usize,
            c"h(0.0)",
            c"h(-0.0)",
            c"../../test/unittests/base/hashing-unittest.cc",
            30
        );
    }
}

pub static HASHING_TEST_HASH_DOUBLE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_hash_double_zero_test_test_info() {
    *HASHING_TEST_HASH_DOUBLE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashDoubleZero".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    28,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                28,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                28,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashDoubleZeroTest>(
                    TestFactoryImpl::<HashingTestHashDoubleZeroTest>::new_hashing_test_hash_double_zero_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashingTestHashDoubleZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashDoubleZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub delete: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub set_up: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub test_body: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub setup: unsafe fn(*mut HashingTestHashDoubleZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashDoubleZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashDoubleZeroTestVtable {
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

#[inline]
pub unsafe fn get_random_seed_from_flag(random_seed: i32) -> isize {
    if random_seed != 0 { random_seed as isize } else { TimeTicks::now().to_internal_value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest<T> {
    pub base: Test,
    pub rng: RandomNumberGenerator,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] HashingTest<T>, base: Test);

impl HashingTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_F64_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_F32_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_I32_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_I64_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_ISIZE_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_I16_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_I8_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_U8_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_U32_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_U64_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_USIZE_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl HashingTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_U16_VTABLE));
        self.rng.construct_with_seed(get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()));
    }
}

impl<T: Copy> HashingTest<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn rng(&self) -> Ptr<RandomNumberGenerator> { self.rng.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestVtable<T> {
    pub destroy: unsafe fn(*mut HashingTest<T>),
    pub delete: unsafe fn(*mut HashingTest<T>),
    pub set_up: unsafe fn(*mut HashingTest<T>),
    pub tear_down: unsafe fn(*mut HashingTest<T>),
    pub test_body: unsafe fn(*mut HashingTest<T>),
    pub setup: unsafe fn(*mut HashingTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub static HASHING_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<f64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<f32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<i64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestVtable::<isize> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<i16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<u64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestVtable::<usize> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestVtable::<u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestEqualToImpliesSameHashCodeTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE));
    }
}

impl<gtest_TypeParam_: Copy> HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(&self)
    where
        ostream: Shl<gtest_TypeParam_>,
        equal_to<gtest_TypeParam_>: Call<gtest_TypeParam_>,
        gtest_TypeParam_: HashValueWithId,
    {
        let h = rt::room::<hash<gtest_TypeParam_>>();
        let e = rt::room::<equal_to<gtest_TypeParam_>>();
        rt::local!(values, [gtest_TypeParam_; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<gtest_TypeParam_>());
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        74,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    75,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if <equal_to<gtest_TypeParam_> as Call<gtest_TypeParam_>>::call(&e, v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut h.call(v1)),
                                        Ptr::to(&mut h.call(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        77
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE));
    }

    pub unsafe fn test_body_i32(&self) {
        let h = rt::room!(hash<i32>);
        let e = rt::room!(equal_to<i32>);
        rt::local!(values, [i32; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<i32>());
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        74,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    75,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if e.call_2(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut h.call_i32(v1)),
                                        Ptr::to(&mut h.call_i32(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        77
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE));
    }

    pub unsafe fn test_body_i8(&self) {
        let h = rt::room!(hash<i8>);
        let e = rt::room!(equal_to<i8>);
        rt::local!(values, [i8; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values));
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        74,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_i8(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    75,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_i8(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if e.call_i8(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut h.call(v1)),
                                        Ptr::to(&mut h.call(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        77
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body_u8(&self) {
        let h = rt::room!(hash<u8>);
        let e = rt::room!(equal_to<u8>);
        rt::local!(values, [u8; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values));
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        74,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_3(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    75,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_3(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if e.call_2(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut h.call_u8(v1)),
                                        Ptr::to(&mut h.call_u8(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        77
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE));
    }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE));
    }
}

pub static GTEST_HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_equal_to_implies_same_hash_code_registered() {
    *GTEST_HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 69));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestEqualToImpliesSameHashCodeTest<i8>,
            TypesIsizeI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u8>,
            TypesUsizeI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<i16>,
            TypesI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u16>,
            TypesU64F32,
            HashingTestEqualToImpliesSameHashCodeTest<i32>,
            TypesI8F32,
            HashingTestEqualToImpliesSameHashCodeTest<u32>,
            TypesU8F32,
            HashingTestEqualToImpliesSameHashCodeTest<isize>,
            TypesI16F32,
            HashingTestEqualToImpliesSameHashCodeTest<usize>,
            TypesU16F32,
            HashingTestEqualToImpliesSameHashCodeTest<i64>,
            HashingTestEqualToImpliesSameHashCodeTest<u64>,
            HashingTestEqualToImpliesSameHashCodeTest<i8>,
            HashingTestEqualToImpliesSameHashCodeTest<u8>,
            HashingTestEqualToImpliesSameHashCodeTest<i16>,
            HashingTestEqualToImpliesSameHashCodeTest<u16>,
            HashingTestEqualToImpliesSameHashCodeTest<i32>,
            HashingTestEqualToImpliesSameHashCodeTest<u32>,
            HashingTestEqualToImpliesSameHashCodeTest<isize>,
            HashingTestEqualToImpliesSameHashCodeTest<usize>,
            HashingTestEqualToImpliesSameHashCodeTest<f32>,
            HashingTestEqualToImpliesSameHashCodeTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"EqualToImpliesSameHashCode".p(), 0, t_3)
    };
}

rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<f64> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<f32> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<i32> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<i64> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<isize> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<i16> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<i8> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<u8> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<u32> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<u64> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<usize> as Construct_3: construct(&self) = Self::construct);
rt::forward!(HashingTestEqualToImpliesSameHashCodeTest<u16> as Construct_3: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestEqualToImpliesSameHashCodeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<f64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<f32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_i32() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i16> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_i8() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_u8() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u16> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashEqualsHashValueTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestHashEqualsHashValueTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestHashEqualsHashValueTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            self.rng().next_bytes(v.p().cast(), size_of::<f64>());
            let h = rt::room!(hash<f64>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_f64(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl<gtest_TypeParam_: Copy> HashingTestHashEqualsHashValueTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }
}

impl HashingTestHashEqualsHashValueTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            self.rng().next_bytes(v.p().cast(), size_of::<f32>());
            let h = rt::room!(hash<f32>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_f32(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i32>());
            let h = rt::room!(hash<i32>);
            expect_eq_2!(
                Ptr::to(&mut h.call_i32(v)),
                Ptr::to(&mut hash_value_i32(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i64>());
            let h = rt::room!(hash<i64>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_i64(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_ISIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: isize = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<isize>());
            let h = rt::room!(hash<isize>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_isize(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i16>());
            let h = rt::room!(hash<i16>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_i16(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i8>());
            let h = rt::room!(hash<i8>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_i8(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u8>());
            let h = rt::room!(hash<u8>);
            expect_eq_2!(
                Ptr::to(&mut h.call_u8(v)),
                Ptr::to(&mut hash_value_u8(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u32>());
            let h = rt::room!(hash<u32>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_u32(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u64>());
            let h = rt::room!(hash<u64>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_u64(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_USIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: usize = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<usize>());
            let h = rt::room!(hash<usize>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_usize(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

impl HashingTestHashEqualsHashValueTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u16>());
            let h = rt::room!(hash<u16>);
            expect_eq_2!(
                Ptr::to(&mut h.call(v)),
                Ptr::to(&mut hash_value_u16(v)),
                usize,
                usize,
                c"h(v)",
                c"hash_value(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                88
            );
        }
    }
}

pub static GTEST_HASHING_TEST_HASH_EQUALS_HASH_VALUE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_equals_hash_value_registered() {
    *GTEST_HASHING_TEST_HASH_EQUALS_HASH_VALUE_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 83));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashEqualsHashValueTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashEqualsHashValueTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashEqualsHashValueTest<i16>,
            TypesI64F32,
            HashingTestHashEqualsHashValueTest<u16>,
            TypesU64F32,
            HashingTestHashEqualsHashValueTest<i32>,
            TypesI8F32,
            HashingTestHashEqualsHashValueTest<u32>,
            TypesU8F32,
            HashingTestHashEqualsHashValueTest<isize>,
            TypesI16F32,
            HashingTestHashEqualsHashValueTest<usize>,
            TypesU16F32,
            HashingTestHashEqualsHashValueTest<i64>,
            HashingTestHashEqualsHashValueTest<u64>,
            HashingTestHashEqualsHashValueTest<i8>,
            HashingTestHashEqualsHashValueTest<u8>,
            HashingTestHashEqualsHashValueTest<i16>,
            HashingTestHashEqualsHashValueTest<u16>,
            HashingTestHashEqualsHashValueTest<i32>,
            HashingTestHashEqualsHashValueTest<u32>,
            HashingTestHashEqualsHashValueTest<isize>,
            HashingTestHashEqualsHashValueTest<usize>,
            HashingTestHashEqualsHashValueTest<f32>,
            HashingTestHashEqualsHashValueTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"HashEqualsHashValue".p(), 0, t_3)
    };
}

rt::forward!(HashingTestHashEqualsHashValueTest<f64> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<f32> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<i32> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<i64> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<isize> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<i16> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<i8> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<u8> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<u32> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<u64> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<usize> as Construct_4: construct(&self) = Self::construct);
rt::forward!(HashingTestHashEqualsHashValueTest<u16> as Construct_4: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashEqualsHashValueTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<f64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<f32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i16> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i8> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u8> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u16> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestHashIsStatelessTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestHashIsStatelessTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<f64>);
        let h2 = rt::room!(hash<f64>);
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            self.rng().next_bytes(v.p().cast(), size_of::<f64>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl<gtest_TypeParam_: Copy> HashingTestHashIsStatelessTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }
}

impl HashingTestHashIsStatelessTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_F32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<f32>);
        let h2 = rt::room!(hash<f32>);
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            self.rng().next_bytes(v.p().cast(), size_of::<f32>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<i32>);
        let h2 = rt::room!(hash<i32>);
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i32>());
            expect_eq_2!(
                Ptr::to(&mut h1.call_i32(v)),
                Ptr::to(&mut h2.call_i32(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<i64>);
        let h2 = rt::room!(hash<i64>);
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i64>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_ISIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<isize>);
        let h2 = rt::room!(hash<isize>);
        for _ in 0..128i32 {
            let mut v: isize = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<isize>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<i16>);
        let h2 = rt::room!(hash<i16>);
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i16>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<i8>);
        let h2 = rt::room!(hash<i8>);
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i8>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<u8>);
        let h2 = rt::room!(hash<u8>);
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u8>());
            expect_eq_2!(
                Ptr::to(&mut h1.call_u8(v)),
                Ptr::to(&mut h2.call_u8(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<u32>);
        let h2 = rt::room!(hash<u32>);
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u32>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<u64>);
        let h2 = rt::room!(hash<u64>);
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u64>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_USIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<usize>);
        let h2 = rt::room!(hash<usize>);
        for _ in 0..128i32 {
            let mut v: usize = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<usize>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

impl HashingTestHashIsStatelessTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let h1 = rt::room!(hash<u16>);
        let h2 = rt::room!(hash<u16>);
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u16>());
            expect_eq_2!(
                Ptr::to(&mut h1.call(v)),
                Ptr::to(&mut h2.call(v)),
                usize,
                usize,
                c"h1(v)",
                c"h2(v)",
                c"../../test/unittests/base/hashing-unittest.cc",
                97
            );
        }
    }
}

pub static GTEST_HASHING_TEST_HASH_IS_STATELESS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_is_stateless_registered() {
    *GTEST_HASHING_TEST_HASH_IS_STATELESS_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 92));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashIsStatelessTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashIsStatelessTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashIsStatelessTest<i16>,
            TypesI64F32,
            HashingTestHashIsStatelessTest<u16>,
            TypesU64F32,
            HashingTestHashIsStatelessTest<i32>,
            TypesI8F32,
            HashingTestHashIsStatelessTest<u32>,
            TypesU8F32,
            HashingTestHashIsStatelessTest<isize>,
            TypesI16F32,
            HashingTestHashIsStatelessTest<usize>,
            TypesU16F32,
            HashingTestHashIsStatelessTest<i64>,
            HashingTestHashIsStatelessTest<u64>,
            HashingTestHashIsStatelessTest<i8>,
            HashingTestHashIsStatelessTest<u8>,
            HashingTestHashIsStatelessTest<i16>,
            HashingTestHashIsStatelessTest<u16>,
            HashingTestHashIsStatelessTest<i32>,
            HashingTestHashIsStatelessTest<u32>,
            HashingTestHashIsStatelessTest<isize>,
            HashingTestHashIsStatelessTest<usize>,
            HashingTestHashIsStatelessTest<f32>,
            HashingTestHashIsStatelessTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"HashIsStateless".p(), 0, t_3)
    };
}

rt::forward!(HashingTestHashIsStatelessTest<f64> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<f32> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<i32> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<i64> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<isize> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<i16> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<i8> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<u8> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<u32> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<u64> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<usize> as Construct_6: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsStatelessTest<u16> as Construct_6: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<f64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<f32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i16> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i8> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u8> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u16> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestHashIsOkishTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestHashIsOkishTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetF64::construct());
        for _ in 0..128usize {
            let mut v = 0.0f64;
            self.rng().next_bytes(v.p().cast(), size_of::<f64>());
            vs.insert_copy_2(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut();
        let end = vs.end_mut();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<f64>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl<gtest_TypeParam_: Copy> HashingTestHashIsOkishTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }
}

impl HashingTestHashIsOkishTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetF32::construct());
        for _ in 0..128usize {
            let mut v = 0.0f32;
            self.rng().next_bytes(v.p().cast(), size_of::<f32>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<f32>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetI32AllocatorI32::construct());
        for _ in 0..128usize {
            let mut v: i32 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i32>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<i32>);
                hs.insert_move(Ptr::to(&mut h.call_i32(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetI64::construct());
        for _ in 0..128usize {
            let mut v: i64 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i64>());
            vs.insert_copy_2(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut();
        let end = vs.end_mut();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<i64>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetIsize::construct());
        for _ in 0..128usize {
            let mut v: isize = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<isize>());
            vs.insert_copy_2(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut();
        let end = vs.end_mut();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<isize>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetI16::construct());
        for _ in 0..128usize {
            let mut v: i16 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i16>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<i16>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetI8::construct());
        for _ in 0..128usize {
            let mut v: i8 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<i8>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<i8>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetU8::construct());
        for _ in 0..128usize {
            let mut v: u8 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u8>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<u8>);
                hs.insert_move(Ptr::to(&mut h.call_u8(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetU32Allocator::construct());
        for _ in 0..128usize {
            let mut v: u32 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u32>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<u32>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetU64::construct());
        for _ in 0..128usize {
            let mut v: u64 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u64>());
            vs.insert_copy_2(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut();
        let end = vs.end_mut();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<u64>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetUsizeAllocator::construct());
        for _ in 0..128usize {
            let mut v: usize = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<usize>());
            vs.insert_copy_2(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut();
        let end = vs.end_mut();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<usize>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

impl HashingTestHashIsOkishTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        rt::object!(vs = SetU16::construct());
        for _ in 0..128usize {
            let mut v: u16 = 0;
            self.rng().next_bytes(v.p().cast(), size_of::<u16>());
            vs.insert_copy(v.p());
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let begin = vs.begin_mut_2();
        let end = vs.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = begin.deref();
                let h = rt::room!(hash<u16>);
                hs.insert_move(Ptr::to(&mut h.call(*v)));
            }
            begin.inc();
        }
        expect_le_2!(
            Ptr::to(&mut (vs.size() / 4)),
            Ptr::to(&mut hs.size()),
            c"vs.size() / 4u",
            c"hs.size()",
            c"../../test/unittests/base/hashing-unittest.cc",
            113
        );
    }
}

pub static GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_is_okish_registered() {
    *GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 101));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashIsOkishTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashIsOkishTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashIsOkishTest<i16>,
            TypesI64F32,
            HashingTestHashIsOkishTest<u16>,
            TypesU64F32,
            HashingTestHashIsOkishTest<i32>,
            TypesI8F32,
            HashingTestHashIsOkishTest<u32>,
            TypesU8F32,
            HashingTestHashIsOkishTest<isize>,
            TypesI16F32,
            HashingTestHashIsOkishTest<usize>,
            TypesU16F32,
            HashingTestHashIsOkishTest<i64>,
            HashingTestHashIsOkishTest<u64>,
            HashingTestHashIsOkishTest<i8>,
            HashingTestHashIsOkishTest<u8>,
            HashingTestHashIsOkishTest<i16>,
            HashingTestHashIsOkishTest<u16>,
            HashingTestHashIsOkishTest<i32>,
            HashingTestHashIsOkishTest<u32>,
            HashingTestHashIsOkishTest<isize>,
            HashingTestHashIsOkishTest<usize>,
            HashingTestHashIsOkishTest<f32>,
            HashingTestHashIsOkishTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"HashIsOkish".p(), 0, t_3)
    };
}

rt::forward!(HashingTestHashIsOkishTest<f64> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<f32> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<i32> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<i64> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<isize> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<i16> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<i8> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<u8> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<u32> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<u64> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<usize> as Construct_5: construct(&self) = Self::construct);
rt::forward!(HashingTestHashIsOkishTest<u16> as Construct_5: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<f64> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<f32> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i32> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i64> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsOkishTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsOkishTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i16> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i8> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u32> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u64> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsOkishTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashIsOkishTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestHashValueArrayUsesHashRangeTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F64_VTABLE));
    }
}

impl<gtest_TypeParam_: Copy> HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(&self)
    where
        Hasher: AddRange<Ptr<gtest_TypeParam_>>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<gtest_TypeParam_>());
        expect_eq_2!(
            Ptr::to(&mut hash_range::<Ptr<gtest_TypeParam_>>(
                values.cast(),
                values.cast::<gtest_TypeParam_>().add(rt::len(values))
            )),
            Ptr::to(&mut hash_value_array(values)),
            usize,
            usize,
            c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))",
            c"hash_value(values)",
            c"../../test/unittests/base/hashing-unittest.cc",
            119
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }

    pub unsafe fn test_body_2(&self)
    where
        Hasher: AddRange<Ptr<gtest_TypeParam_>>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        self.rng().next_bytes(values.cast(), rt::len(values));
        expect_eq_2!(
            Ptr::to(&mut hash_range::<Ptr<gtest_TypeParam_>>(
                values.cast(),
                values.cast::<gtest_TypeParam_>().add(rt::len(values))
            )),
            Ptr::to(&mut hash_value_array(values)),
            usize,
            usize,
            c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))",
            c"hash_value(values)",
            c"../../test/unittests/base/hashing-unittest.cc",
            119
        );
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE));
    }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE));
    }
}

pub static GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_value_array_uses_hash_range_registered() {
    *GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 116));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashValueArrayUsesHashRangeTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<i16>,
            TypesI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u16>,
            TypesU64F32,
            HashingTestHashValueArrayUsesHashRangeTest<i32>,
            TypesI8F32,
            HashingTestHashValueArrayUsesHashRangeTest<u32>,
            TypesU8F32,
            HashingTestHashValueArrayUsesHashRangeTest<isize>,
            TypesI16F32,
            HashingTestHashValueArrayUsesHashRangeTest<usize>,
            TypesU16F32,
            HashingTestHashValueArrayUsesHashRangeTest<i64>,
            HashingTestHashValueArrayUsesHashRangeTest<u64>,
            HashingTestHashValueArrayUsesHashRangeTest<i8>,
            HashingTestHashValueArrayUsesHashRangeTest<u8>,
            HashingTestHashValueArrayUsesHashRangeTest<i16>,
            HashingTestHashValueArrayUsesHashRangeTest<u16>,
            HashingTestHashValueArrayUsesHashRangeTest<i32>,
            HashingTestHashValueArrayUsesHashRangeTest<u32>,
            HashingTestHashValueArrayUsesHashRangeTest<isize>,
            HashingTestHashValueArrayUsesHashRangeTest<usize>,
            HashingTestHashValueArrayUsesHashRangeTest<f32>,
            HashingTestHashValueArrayUsesHashRangeTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"HashValueArrayUsesHashRange".p(), 0, t_3)
    };
}

rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<f64> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<f32> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<i32> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<i64> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<isize> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<i16> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<i8> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<u8> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<u32> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<u64> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<usize> as Construct_8: construct(&self) = Self::construct);
rt::forward!(HashingTestHashValueArrayUsesHashRangeTest<u16> as Construct_8: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashValueArrayUsesHashRangeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<f64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<f32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i16> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_2() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_2() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u16> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestHashSpanUsesHashRangeTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE));
    }
}

impl<gtest_TypeParam_: Copy> HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(&self)
    where
        Hasher: AddRange<Ptr<gtest_TypeParam_>>
            + AddRange<__wrap_iter<Ptr<gtest_TypeParam_>>>
            + AddRange<__wrap_iter<Ptr<gtest_TypeParam_>>>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<gtest_TypeParam_>());
        let expected =
            hash_range::<Ptr<gtest_TypeParam_>>(values.cast(), values.cast::<gtest_TypeParam_>().add(rt::len(values)));
        let dynamic_span = span::from_arr(values);
        let const_dynamic_span = span::from_arr(values);
        let static_span = span_2::new(values);
        let const_static_span = span_2::new(values);
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(dynamic_span)
            ),
            usize,
            usize,
            c"expected",
            c"hash<std::span<TypeParam>>{}(dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            132
        );
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(const_dynamic_span)
            ),
            usize,
            usize,
            c"expected",
            c"hash<std::span<const TypeParam>>{}(const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            133
        );
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128>(static_span)
            ),
            usize,
            usize,
            c"expected",
            c"(hash<std::span<TypeParam, 128>>{}(static_span))",
            c"../../test/unittests/base/hashing-unittest.cc",
            134
        );
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128>(const_static_span)
            ),
            usize,
            usize,
            c"expected",
            c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))",
            c"../../test/unittests/base/hashing-unittest.cc",
            136
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(dynamic_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            138
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(const_dynamic_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            139
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span(static_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            140
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span(const_static_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(const_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            141
        );
        let expected_combined = Ptr::to(&mut Hasher::new()).add_hash(expected).hash();
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(dynamic_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            144
        );
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(const_dynamic_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            145
        );
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128>, _>(static_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            146
        );
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128>, _>(const_static_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(const_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            147
        );
        let expected_empty = hash_range::<Ptr<gtest_TypeParam_>>(values.cast(), values.cast());
        let empty_dynamic_span = span::<gtest_TypeParam_>::new();
        let empty_const_dynamic_span = span::<gtest_TypeParam_>::new();
        let empty_static_span = span_2::<gtest_TypeParam_, 0>::with_first(values.cast(), 0);
        expect_eq!(
            expected_empty.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_dynamic_span)
            ),
            usize,
            usize,
            c"expected_empty",
            c"hash<std::span<TypeParam>>{}(empty_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            154
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_const_dynamic_span)
            ),
            usize,
            usize,
            c"expected_empty",
            c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            156
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(
                &mut hash::<span_2<gtest_TypeParam_, 0>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 0>(empty_static_span)
            ),
            usize,
            usize,
            c"expected_empty",
            c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))",
            c"../../test/unittests/base/hashing-unittest.cc",
            158
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(empty_dynamic_span)),
            usize,
            usize,
            c"expected_empty",
            c"hash_value(empty_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            160
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(empty_const_dynamic_span)),
            usize,
            usize,
            c"expected_empty",
            c"hash_value(empty_const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            161
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(&mut hash_value_span(empty_static_span)),
            usize,
            usize,
            c"expected_empty",
            c"hash_value(empty_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            162
        );
        let expected_empty_combined = Ptr::to(&mut Hasher::new()).add_hash(expected_empty).hash();
        expect_eq!(
            expected_empty_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(empty_dynamic_span)),
            usize,
            usize,
            c"expected_empty_combined",
            c"Hasher::Combine(empty_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            166
        );
        expect_eq!(
            expected_empty_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(empty_const_dynamic_span)),
            usize,
            usize,
            c"expected_empty_combined",
            c"Hasher::Combine(empty_const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            167
        );
        expect_eq_2!(
            expected_empty_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 0>, _>(empty_static_span)),
            usize,
            usize,
            c"expected_empty_combined",
            c"Hasher::Combine(empty_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            168
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }

    pub unsafe fn test_body_2(&self)
    where
        Hasher: AddRange<Ptr<gtest_TypeParam_>>
            + AddRange<__wrap_iter<Ptr<gtest_TypeParam_>>>
            + AddRange<__wrap_iter<Ptr<gtest_TypeParam_>>>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        self.rng().next_bytes(values.cast(), rt::len(values));
        let expected =
            hash_range::<Ptr<gtest_TypeParam_>>(values.cast(), values.cast::<gtest_TypeParam_>().add(rt::len(values)));
        let dynamic_span = span::from_arr(values);
        let const_dynamic_span = span::from_arr(values);
        let static_span = span_2::new(values);
        let const_static_span = span_2::new(values);
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(dynamic_span)
            ),
            usize,
            usize,
            c"expected",
            c"hash<std::span<TypeParam>>{}(dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            132
        );
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(const_dynamic_span)
            ),
            usize,
            usize,
            c"expected",
            c"hash<std::span<const TypeParam>>{}(const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            133
        );
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128>(static_span)
            ),
            usize,
            usize,
            c"expected",
            c"(hash<std::span<TypeParam, 128>>{}(static_span))",
            c"../../test/unittests/base/hashing-unittest.cc",
            134
        );
        expect_eq!(
            expected.p(),
            Ptr::to(
                &mut hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128>(const_static_span)
            ),
            usize,
            usize,
            c"expected",
            c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))",
            c"../../test/unittests/base/hashing-unittest.cc",
            136
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(dynamic_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            138
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(const_dynamic_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            139
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span(static_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            140
        );
        expect_eq!(
            expected.p(),
            Ptr::to(&mut hash_value_span(const_static_span)),
            usize,
            usize,
            c"expected",
            c"hash_value(const_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            141
        );
        let expected_combined = Ptr::to(&mut Hasher::new()).add_hash(expected).hash();
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(dynamic_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            144
        );
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(const_dynamic_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            145
        );
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128>, _>(static_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            146
        );
        expect_eq!(
            expected_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128>, _>(const_static_span)),
            usize,
            usize,
            c"expected_combined",
            c"Hasher::Combine(const_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            147
        );
        let expected_empty = hash_range::<Ptr<gtest_TypeParam_>>(values.cast(), values.cast());
        let empty_dynamic_span = span::<gtest_TypeParam_>::new();
        let empty_const_dynamic_span = span::<gtest_TypeParam_>::new();
        let empty_static_span = span_2::<gtest_TypeParam_, 0>::with_first(values.cast(), 0);
        expect_eq!(
            expected_empty.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_dynamic_span)
            ),
            usize,
            usize,
            c"expected_empty",
            c"hash<std::span<TypeParam>>{}(empty_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            154
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(
                &mut hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_const_dynamic_span)
            ),
            usize,
            usize,
            c"expected_empty",
            c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            156
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(
                &mut hash::<span_2<gtest_TypeParam_, 0>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 0>(empty_static_span)
            ),
            usize,
            usize,
            c"expected_empty",
            c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))",
            c"../../test/unittests/base/hashing-unittest.cc",
            158
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(empty_dynamic_span)),
            usize,
            usize,
            c"expected_empty",
            c"hash_value(empty_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            160
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(&mut hash_value_span_18446744073709551615(empty_const_dynamic_span)),
            usize,
            usize,
            c"expected_empty",
            c"hash_value(empty_const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            161
        );
        expect_eq!(
            expected_empty.p(),
            Ptr::to(&mut hash_value_span(empty_static_span)),
            usize,
            usize,
            c"expected_empty",
            c"hash_value(empty_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            162
        );
        let expected_empty_combined = Ptr::to(&mut Hasher::new()).add_hash(expected_empty).hash();
        expect_eq!(
            expected_empty_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(empty_dynamic_span)),
            usize,
            usize,
            c"expected_empty_combined",
            c"Hasher::Combine(empty_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            166
        );
        expect_eq!(
            expected_empty_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span<gtest_TypeParam_>, _>(empty_const_dynamic_span)),
            usize,
            usize,
            c"expected_empty_combined",
            c"Hasher::Combine(empty_const_dynamic_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            167
        );
        expect_eq_2!(
            expected_empty_combined.p(),
            Ptr::to(&mut Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 0>, _>(empty_static_span)),
            usize,
            usize,
            c"expected_empty_combined",
            c"Hasher::Combine(empty_static_span)",
            c"../../test/unittests/base/hashing-unittest.cc",
            168
        );
    }
}

impl HashingTestHashSpanUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE));
    }
}

impl HashingTestHashSpanUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE));
    }
}

pub static GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_span_uses_hash_range_registered() {
    *GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 122));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashSpanUsesHashRangeTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashSpanUsesHashRangeTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashSpanUsesHashRangeTest<i16>,
            TypesI64F32,
            HashingTestHashSpanUsesHashRangeTest<u16>,
            TypesU64F32,
            HashingTestHashSpanUsesHashRangeTest<i32>,
            TypesI8F32,
            HashingTestHashSpanUsesHashRangeTest<u32>,
            TypesU8F32,
            HashingTestHashSpanUsesHashRangeTest<isize>,
            TypesI16F32,
            HashingTestHashSpanUsesHashRangeTest<usize>,
            TypesU16F32,
            HashingTestHashSpanUsesHashRangeTest<i64>,
            HashingTestHashSpanUsesHashRangeTest<u64>,
            HashingTestHashSpanUsesHashRangeTest<i8>,
            HashingTestHashSpanUsesHashRangeTest<u8>,
            HashingTestHashSpanUsesHashRangeTest<i16>,
            HashingTestHashSpanUsesHashRangeTest<u16>,
            HashingTestHashSpanUsesHashRangeTest<i32>,
            HashingTestHashSpanUsesHashRangeTest<u32>,
            HashingTestHashSpanUsesHashRangeTest<isize>,
            HashingTestHashSpanUsesHashRangeTest<usize>,
            HashingTestHashSpanUsesHashRangeTest<f32>,
            HashingTestHashSpanUsesHashRangeTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"HashSpanUsesHashRange".p(), 0, t_3)
    };
}

rt::forward!(HashingTestHashSpanUsesHashRangeTest<f64> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<f32> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<i32> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<i64> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<isize> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<i16> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<i8> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<u8> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<u32> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<u64> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<usize> as Construct_7: construct(&self) = Self::construct);
rt::forward!(HashingTestHashSpanUsesHashRangeTest<u16> as Construct_7: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashSpanUsesHashRangeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<f64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<f32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i16> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_2() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_2() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u32> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u64> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u16> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestBitEqualToTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestBitEqualToTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToF64);
        for _ in 0..128usize {
            let mut v1 = 0.0f64;
            let mut v2 = 0.0f64;
            self.rng().next_bytes(v1.p().cast(), size_of::<f64>());
            self.rng().next_bytes(v2.p().cast(), size_of::<f64>());
            expect_pred2_2!(
                pred,
                v1.p(),
                v1.p(),
                c"pred",
                c"v1",
                c"v1",
                c"../../test/unittests/base/hashing-unittest.cc",
                177
            );
            expect_pred2_2!(
                pred,
                v2.p(),
                v2.p(),
                c"pred",
                c"v2",
                c"v2",
                c"../../test/unittests/base/hashing-unittest.cc",
                178
            );
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<f64>()) == 0)
                ),
                Ptr::to(&mut pred.call(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl<gtest_TypeParam_: Copy> HashingTestBitEqualToTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }
}

impl HashingTestBitEqualToTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToF32);
        for _ in 0..128usize {
            let mut v1 = 0.0f32;
            let mut v2 = 0.0f32;
            self.rng().next_bytes(v1.p().cast(), size_of::<f32>());
            self.rng().next_bytes(v2.p().cast(), size_of::<f32>());
            expect_pred2_3!(
                pred,
                v1.p(),
                v1.p(),
                c"pred",
                c"v1",
                c"v1",
                c"../../test/unittests/base/hashing-unittest.cc",
                177
            );
            expect_pred2_3!(
                pred,
                v2.p(),
                v2.p(),
                c"pred",
                c"v2",
                c"v2",
                c"../../test/unittests/base/hashing-unittest.cc",
                178
            );
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<f32>()) == 0)
                ),
                Ptr::to(&mut pred.call(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToI32);
        for _ in 0..128usize {
            let mut v1: i32 = 0;
            let mut v2: i32 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<i32>());
            self.rng().next_bytes(v2.p().cast(), size_of::<i32>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToI32, i32, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToI32, i32, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<i32>()) == 0)
                ),
                Ptr::to(&mut equal_to::<i32> { _empty: 0, _of: PhantomData }.call_2(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToI64);
        for _ in 0..128usize {
            let mut v1: i64 = 0;
            let mut v2: i64 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<i64>());
            self.rng().next_bytes(v2.p().cast(), size_of::<i64>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToI64, i64, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToI64, i64, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<i64>()) == 0)
                ),
                Ptr::to(&mut equal_to::<i64> { _empty: 0, _of: PhantomData }.call_i64(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToIsize);
        for _ in 0..128usize {
            let mut v1: isize = 0;
            let mut v2: isize = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<isize>());
            self.rng().next_bytes(v2.p().cast(), size_of::<isize>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToIsize, isize, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToIsize, isize, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<isize>())
                        == 0)
                ),
                Ptr::to(&mut equal_to::<isize> { _empty: 0, _of: PhantomData }.call_isize(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToI16);
        for _ in 0..128usize {
            let mut v1: i16 = 0;
            let mut v2: i16 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<i16>());
            self.rng().next_bytes(v2.p().cast(), size_of::<i16>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToI16, i16, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToI16, i16, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<i16>()) == 0)
                ),
                Ptr::to(&mut equal_to::<i16> { _empty: 0, _of: PhantomData }.call_i16(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToI8);
        for _ in 0..128usize {
            let mut v1: i8 = 0;
            let mut v2: i8 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<i8>());
            self.rng().next_bytes(v2.p().cast(), size_of::<i8>());
            {
                rt::object!(AssertionResult, mut gtest_ar = assert_pred2_helper_i8(c"pred".p(), c"v1".p(), c"v1".p(), pred, v1.p(), v1.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            177,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = assert_pred2_helper_i8(c"pred".p(), c"v2".p(), c"v2".p(), pred, v2.p(), v2.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            178,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<i8>()) == 0)
                ),
                Ptr::to(&mut equal_to::<i8> { _empty: 0, _of: PhantomData }.call_i8(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToU8);
        for _ in 0..128usize {
            let mut v1: u8 = 0;
            let mut v2: u8 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<u8>());
            self.rng().next_bytes(v2.p().cast(), size_of::<u8>());
            {
                rt::object!(AssertionResult, mut gtest_ar = assert_pred2_helper_u8(c"pred".p(), c"v1".p(), c"v1".p(), pred, v1.p(), v1.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            177,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = assert_pred2_helper_u8(c"pred".p(), c"v2".p(), c"v2".p(), pred, v2.p(), v2.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            178,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<u8>()) == 0)
                ),
                Ptr::to(&mut equal_to::<u8> { _empty: 0, _of: PhantomData }.call_2(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToU32);
        for _ in 0..128usize {
            let mut v1: u32 = 0;
            let mut v2: u32 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<u32>());
            self.rng().next_bytes(v2.p().cast(), size_of::<u32>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToU32, u32, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToU32, u32, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<u32>()) == 0)
                ),
                Ptr::to(&mut equal_to::<u32> { _empty: 0, _of: PhantomData }.call_2(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToU64);
        for _ in 0..128usize {
            let mut v1: u64 = 0;
            let mut v2: u64 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<u64>());
            self.rng().next_bytes(v2.p().cast(), size_of::<u64>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToU64, u64, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToU64, u64, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<u64>()) == 0)
                ),
                Ptr::to(&mut equal_to::<u64> { _empty: 0, _of: PhantomData }.call_u64(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToUsize);
        for _ in 0..128usize {
            let mut v1: usize = 0;
            let mut v2: usize = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<usize>());
            self.rng().next_bytes(v2.p().cast(), size_of::<usize>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToUsize, usize, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToUsize, usize, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<usize>())
                        == 0)
                ),
                Ptr::to(&mut equal_to::<usize> { _empty: 0, _of: PhantomData }.call_usize(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

impl HashingTestBitEqualToTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToU16);
        for _ in 0..128usize {
            let mut v1: u16 = 0;
            let mut v2: u16 = 0;
            self.rng().next_bytes(v1.p().cast(), size_of::<u16>());
            self.rng().next_bytes(v2.p().cast(), size_of::<u16>());
            expect_pred2!(pred, v1.p(), v1.p(), BitEqualToU16, u16, c"v1", 177);
            expect_pred2!(pred, v2.p(), v2.p(), BitEqualToU16, u16, c"v2", 178);
            expect_eq_2!(
                Ptr::to(
                    &mut (rt::memcmp(v1.p().cast::<rt::c_void>(), v2.p().cast::<rt::c_void>(), size_of::<u16>()) == 0)
                ),
                Ptr::to(&mut equal_to::<u16> { _empty: 0, _of: PhantomData }.call_2(v1, v2)),
                bool,
                bool,
                c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0",
                c"pred(v1, v2)",
                c"../../test/unittests/base/hashing-unittest.cc",
                179
            );
        }
    }
}

pub static GTEST_HASHING_TEST_BIT_EQUAL_TO_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_bit_equal_to_registered() {
    *GTEST_HASHING_TEST_BIT_EQUAL_TO_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 171));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestBitEqualToTest<i8>,
            TypesIsizeI64F32,
            HashingTestBitEqualToTest<u8>,
            TypesUsizeI64F32,
            HashingTestBitEqualToTest<i16>,
            TypesI64F32,
            HashingTestBitEqualToTest<u16>,
            TypesU64F32,
            HashingTestBitEqualToTest<i32>,
            TypesI8F32,
            HashingTestBitEqualToTest<u32>,
            TypesU8F32,
            HashingTestBitEqualToTest<isize>,
            TypesI16F32,
            HashingTestBitEqualToTest<usize>,
            TypesU16F32,
            HashingTestBitEqualToTest<i64>,
            HashingTestBitEqualToTest<u64>,
            HashingTestBitEqualToTest<i8>,
            HashingTestBitEqualToTest<u8>,
            HashingTestBitEqualToTest<i16>,
            HashingTestBitEqualToTest<u16>,
            HashingTestBitEqualToTest<i32>,
            HashingTestBitEqualToTest<u32>,
            HashingTestBitEqualToTest<isize>,
            HashingTestBitEqualToTest<usize>,
            HashingTestBitEqualToTest<f32>,
            HashingTestBitEqualToTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"BitEqualTo".p(), 0, t_3)
    };
}

rt::forward!(HashingTestBitEqualToTest<f64> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<f32> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<i32> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<i64> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<isize> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<i16> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<i8> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<u8> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<u32> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<u64> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<usize> as Construct_2: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToTest<u16> as Construct_2: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<f64> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<f32> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i32> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i64> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToTestVtable::<isize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i16> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i8> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u8> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u32> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u64> {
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToTestVtable::<usize> {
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u16> {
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
            _of: PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>, base: HashingTest<gtest_TypeParam_>);

impl HashingTestBitEqualToImpliesSameBitHashTest<f64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE));
    }

    pub unsafe fn test_body_f64(&self) {
        let h = rt::room!(BitHashF64);
        let e = rt::room!(BitEqualToF64);
        rt::local!(values, [f64; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<f64>());
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        188,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    189,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if e.call(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut h.call(v1)),
                                        Ptr::to(&mut h.call(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        191
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl<gtest_TypeParam_: Copy> HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { HashingTest::<gtest_TypeParam_>::destroy(self); }

    pub unsafe fn test_body<T: Copy, U: Copy>(&self)
    where
        ostream: Shl<gtest_TypeParam_>,
        equal_to<gtest_TypeParam_>: Call<gtest_TypeParam_>,
        gtest_TypeParam_: HashValueWithId,
    {
        let h = rt::room::<T>();
        let e = rt::room::<U>();
        rt::local!(values, [gtest_TypeParam_; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<gtest_TypeParam_>());
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        188,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    189,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if <equal_to<gtest_TypeParam_> as Call<gtest_TypeParam_>>::call(
                                    &(equal_to::<gtest_TypeParam_> { _empty: 0, _of: PhantomData }),
                                    v1,
                                    v2,
                                ) {
                                    expect_eq_2!(
                                        Ptr::to(&mut hash::<gtest_TypeParam_> { _empty: 0, _of: PhantomData }.call(v1)),
                                        Ptr::to(&mut hash::<gtest_TypeParam_> { _empty: 0, _of: PhantomData }.call(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        191
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<f32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<f32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE));
    }

    pub unsafe fn test_body_f32(&self) {
        let h = rt::room!(BitHashF32);
        let e = rt::room!(BitEqualToF32);
        rt::local!(values, [f32; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<f32>());
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        188,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    189,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if e.call(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut h.call(v1)),
                                        Ptr::to(&mut h.call(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        191
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE));
    }

    pub unsafe fn test_body_i32(&self) {
        let h = rt::room!(BitHashI32);
        let e = rt::room!(BitEqualToI32);
        rt::local!(values, [i32; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values) * size_of::<i32>());
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        188,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    189,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if (equal_to::<i32> { _empty: 0, _of: PhantomData }).call_2(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(v1)),
                                        Ptr::to(&mut hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        191
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE));
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<isize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<isize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE));
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE));
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<i8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE));
    }

    pub unsafe fn test_body_i8(&self) {
        let h = rt::room!(BitHashI8);
        let e = rt::room!(BitEqualToI8);
        rt::local!(values, [i8; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values));
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        188,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_i8(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    189,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_i8(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if (equal_to::<i8> { _empty: 0, _of: PhantomData }).call_i8(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut hash::<i8> { _empty: 0, _of: PhantomData }.call(v1)),
                                        Ptr::to(&mut hash::<i8> { _empty: 0, _of: PhantomData }.call(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        191
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u8> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u8>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE));
    }

    pub unsafe fn test_body_u8(&self) {
        let h = rt::room!(BitHashU8);
        let e = rt::room!(BitEqualToU8);
        rt::local!(values, [u8; 32]);
        self.rng().next_bytes(values.cast(), rt::len(values));
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        188,
                        t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v1\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_3(v1),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !v1_done {
                    for v2 in rt::values_in(values) {
                        let mut v2_done = false;
                        while !v2_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    189,
                                    t.shl_i8_array::<3>(Ptr::new(rt::literal(b"v2\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_3(v2),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !v2_done {
                                if (equal_to::<u8> { _empty: 0, _of: PhantomData }).call_2(v1, v2) {
                                    expect_eq_2!(
                                        Ptr::to(&mut hash::<u8> { _empty: 0, _of: PhantomData }.call_u8(v1)),
                                        Ptr::to(&mut hash::<u8> { _empty: 0, _of: PhantomData }.call_u8(v2)),
                                        usize,
                                        usize,
                                        c"h(v1)",
                                        c"h(v2)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        191
                                    );
                                }
                                v2_done = true;
                            }
                        }
                    }
                    v1_done = true;
                }
            }
        }
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u32> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u32>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE));
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u64> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u64>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE));
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<usize> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<usize>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE));
    }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u16> {
    #[inline]
    pub unsafe fn construct(&self) {
        HashingTest::<u16>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE));
    }
}

pub static GTEST_HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_bit_equal_to_implies_same_bit_hash_registered() {
    *GTEST_HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 183));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>());
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestBitEqualToImpliesSameBitHashTest<i8>,
            TypesIsizeI64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<u8>,
            TypesUsizeI64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<i16>,
            TypesI64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<u16>,
            TypesU64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<i32>,
            TypesI8F32,
            HashingTestBitEqualToImpliesSameBitHashTest<u32>,
            TypesU8F32,
            HashingTestBitEqualToImpliesSameBitHashTest<isize>,
            TypesI16F32,
            HashingTestBitEqualToImpliesSameBitHashTest<usize>,
            TypesU16F32,
            HashingTestBitEqualToImpliesSameBitHashTest<i64>,
            HashingTestBitEqualToImpliesSameBitHashTest<u64>,
            HashingTestBitEqualToImpliesSameBitHashTest<i8>,
            HashingTestBitEqualToImpliesSameBitHashTest<u8>,
            HashingTestBitEqualToImpliesSameBitHashTest<i16>,
            HashingTestBitEqualToImpliesSameBitHashTest<u16>,
            HashingTestBitEqualToImpliesSameBitHashTest<i32>,
            HashingTestBitEqualToImpliesSameBitHashTest<u32>,
            HashingTestBitEqualToImpliesSameBitHashTest<isize>,
            HashingTestBitEqualToImpliesSameBitHashTest<usize>,
            HashingTestBitEqualToImpliesSameBitHashTest<f32>,
            HashingTestBitEqualToImpliesSameBitHashTest<f64>,
        >(a, t_2.p(), c"HashingTest".p(), c"BitEqualToImpliesSameBitHash".p(), 0, t_3)
    };
}

rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<f64> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<f32> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<i32> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<i64> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<isize> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<i16> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<i8> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<u8> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<u32> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<u64> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<usize> as Construct: construct(&self) = Self::construct);
rt::forward!(HashingTestBitEqualToImpliesSameBitHashTest<u16> as Construct: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_f64() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_f32() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_i32() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashI64, BitEqualToI64>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<isize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashIsize, BitEqualToIsize>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashI16, BitEqualToI16>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_i8() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body_u8() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u32> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashU32, BitEqualToU32>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashU64, BitEqualToU64>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<usize> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashUsize, BitEqualToUsize>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<BitHashU16, BitEqualToU16>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foo {
    pub x: i32,
    pub y: f64,
}

pub unsafe fn hash_value(v: Ptr<Foo>) -> usize { hash_combine_i32_i32(v.x, v.y.p()) }

rt::forward!(Ptr<Foo> as HashValueWithValue: hash_value(v: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashUsesArgumentDependentLookupTest {
    pub base: Test,
}

rt::derives!(HashingTestHashUsesArgumentDependentLookupTest, base: Test);

impl HashingTestHashUsesArgumentDependentLookupTest {
    pub unsafe fn test_body(&self) {
        for x in rt::values_in(INT_VALUES.p()) {
            let mut x_done = false;
            while !x_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/base/hashing-unittest.cc".p(),
                        214,
                        t.shl_i8_array::<2>(Ptr::new(rt::literal(b"x\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(x),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !x_done {
                    for y in rt::values_in(DOUBLE_VALUES.p()) {
                        let mut y_done = false;
                        while !y_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                                    215,
                                    t.shl_i8_array::<2>(Ptr::new(rt::literal(b"y\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(y),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !y_done {
                                {
                                    let h = rt::room!(hash<Foo>);
                                    let mut foo = Foo { x, y };
                                    expect_eq!(
                                        Ptr::to(&mut hash_combine_i32_i32(x, y.p())),
                                        Ptr::to(&mut h.call_3(foo.p())),
                                        usize,
                                        usize,
                                        c"hash_combine(x, y)",
                                        c"h(foo)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        218
                                    );
                                    let foo_span = span::with_first(foo.p(), 1);
                                    expect_eq!(
                                        Ptr::to(&mut hashing::hash_range(foo.p(), foo.p().add(1))),
                                        Ptr::to(
                                            &mut hash::<span<Foo>> { _empty: 0, _of: PhantomData }.call_foo(foo_span)
                                        ),
                                        usize,
                                        usize,
                                        c"hash_range(&foo, &foo + 1)",
                                        c"hash<std::span<const Foo>>{}(foo_span)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        221
                                    );
                                    expect_eq_2!(
                                        Ptr::to(&mut hashing::hash_range(foo.p(), foo.p().add(1))),
                                        Ptr::to(&mut hashing::hash_value(foo_span)),
                                        usize,
                                        usize,
                                        c"hash_range(&foo, &foo + 1)",
                                        c"hash_value(foo_span)",
                                        c"../../test/unittests/base/hashing-unittest.cc",
                                        222
                                    );
                                }
                                y_done = true;
                            }
                        }
                    }
                    x_done = true;
                }
            }
        }
    }
}

pub static HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashing_test_hash_uses_argument_dependent_lookup_test_test_info() {
    *HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0), c"HashUsesArgumentDependentLookup".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".p(), 208), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashUsesArgumentDependentLookupTest>(TestFactoryImpl::<HashingTestHashUsesArgumentDependentLookupTest>::new_hashing_test_hash_uses_argument_dependent_lookup_test())).0).release().cast())
    };
}

pub static INT_VALUES: rt::Const<[i32; 6]> = rt::Const::new([i32::MIN, -1, 0, 1, 42, i32::MAX]);

pub static DOUBLE_VALUES: rt::Const<[f64; 6]> = rt::Const::new([f64::MIN_POSITIVE, -1.0, 0.0, 0.0, 1.0, f64::MAX]);

impl HashingTestHashUsesArgumentDependentLookupTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashUsesArgumentDependentLookupTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub delete: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub set_up: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub tear_down: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub test_body: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub setup: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashUsesArgumentDependentLookupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashUsesArgumentDependentLookupTestVtable {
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
pub struct HashingTestBitEqualToFloatTest {
    pub base: Test,
}

rt::derives!(HashingTestBitEqualToFloatTest, base: Test);

impl HashingTestBitEqualToFloatTest {
    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToF32);
        expect_false!(
            pred.call(0.0, -0.0),
            c"../../test/unittests/base/hashing-unittest.cc",
            c"pred(0.0f, -0.0f)",
            229
        );
        expect_false!(
            pred.call(-0.0, 0.0),
            c"../../test/unittests/base/hashing-unittest.cc",
            c"pred(-0.0f, 0.0f)",
            230
        );
        let q_nan: f32 = f32::NAN;
        let s_nan: f32 = f32::from_bits(0x7FA00000);
        expect_pred2_3!(
            pred,
            q_nan.p(),
            q_nan.p(),
            c"pred",
            c"qNaN",
            c"qNaN",
            c"../../test/unittests/base/hashing-unittest.cc",
            233
        );
        rt::object!(AssertionResult, mut gtest_ar = assert_pred2_helper_f32(c"pred".p(), c"sNaN".p(), c"sNaN".p(), pred, s_nan.p(), s_nan.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                    234,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_equal_to_float_test_test_info() {
    *HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitEqualToFloat".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    227,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                227,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                227,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitEqualToFloatTest>(
                    TestFactoryImpl::<HashingTestBitEqualToFloatTest>::new_hashing_test_bit_equal_to_float_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashingTestBitEqualToFloatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToFloatTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub delete: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub setup: unsafe fn(*mut HashingTestBitEqualToFloatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToFloatTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToFloatTestVtable {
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
pub struct HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    pub base: Test,
}

rt::derives!(HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest, base: Test);

impl HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    pub unsafe fn test_body(&self) {
        let h = rt::room!(BitHashF32);
        expect_ne_5!(
            Ptr::to(&mut h.call(0.0)),
            Ptr::to(&mut h.call(-0.0)),
            c"h(0.0f)",
            c"h(-0.0f)",
            c"../../test/unittests/base/hashing-unittest.cc",
            239
        );
    }
}

pub static HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test_test_info() {
    *HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0), c"BitHashFloatDifferentForZeroAndMinusZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".p(), 237), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>(TestFactoryImpl::<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test())).0).release().cast())
    };
}

impl HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub delete: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub set_up: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub test_body: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub setup:
        unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable {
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
pub struct HashingTestBitEqualToDoubleTest {
    pub base: Test,
}

rt::derives!(HashingTestBitEqualToDoubleTest, base: Test);

impl HashingTestBitEqualToDoubleTest {
    pub unsafe fn test_body(&self) {
        let pred = rt::room!(BitEqualToF64);
        expect_false!(pred.call(0.0, -0.0), c"../../test/unittests/base/hashing-unittest.cc", c"pred(0.0, -0.0)", 244);
        expect_false!(pred.call(-0.0, 0.0), c"../../test/unittests/base/hashing-unittest.cc", c"pred(-0.0, 0.0)", 245);
        let q_nan: f64 = f64::NAN;
        let s_nan: f64 = f64::from_bits(0x7FF4000000000000);
        expect_pred2_2!(
            pred,
            q_nan.p(),
            q_nan.p(),
            c"pred",
            c"qNaN",
            c"qNaN",
            c"../../test/unittests/base/hashing-unittest.cc",
            248
        );
        rt::object!(AssertionResult, mut gtest_ar = assert_pred2_helper_f64(c"pred".p(), c"sNaN".p(), c"sNaN".p(), pred, s_nan.p(), s_nan.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/hashing-unittest.cc".p(),
                    249,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_equal_to_double_test_test_info() {
    *HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BitEqualToDouble".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/hashing-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    242,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                242,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".p(),
                242,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitEqualToDoubleTest>(
                    TestFactoryImpl::<HashingTestBitEqualToDoubleTest>::new_hashing_test_bit_equal_to_double_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HashingTestBitEqualToDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToDoubleTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub delete: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub setup: unsafe fn(*mut HashingTestBitEqualToDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToDoubleTestVtable {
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
pub struct HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    pub base: Test,
}

rt::derives!(HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest, base: Test);

impl HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    pub unsafe fn test_body(&self) {
        let h = rt::room!(BitHashF64);
        expect_ne_5!(
            Ptr::to(&mut h.call(0.0)),
            Ptr::to(&mut h.call(-0.0)),
            c"h(0.0)",
            c"h(-0.0)",
            c"../../test/unittests/base/hashing-unittest.cc",
            254
        );
    }
}

pub static HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test_test_info() {
    *HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HashingTest".p(), rt::zeroed!(allocator<i8>))).0), c"BitHashDoubleDifferentForZeroAndMinusZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 252)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".p(), 252), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".p(), 252), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>(TestFactoryImpl::<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test())).0).release().cast())
    };
}

impl HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub delete: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub set_up: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub test_body: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub setup:
        unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable {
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
