// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/signature-hashing-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest, UniquePtrWasmSignatureHashingTestSignatureHashingTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::utils::utils::print_f;
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F64, WASM_I32, WASM_I64, WASM_S128};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_signature_hashing_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest {
    pub base: TestWithPlatform,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
}

impl WasmSignatureHashingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WASM_SIGNATURE_HASHING_TEST_VTABLE);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WasmSignatureHashingTestZone".as_ptr());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WASM_SIGNATURE_HASHING_TEST_VTABLE);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn h(
        this: *mut Self,
        params: initializer_list<ValueType>,
        returns: initializer_list<ValueType>,
    ) -> usize {
        let sig = FunctionSig::build::<Zone>(&raw mut (*this).zone, returns, params) as *const FunctionSig;
        SignatureHasher::hash::<FunctionSig>(sig)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTestVtable {
    pub destroy: unsafe fn(*mut WasmSignatureHashingTest),
    pub delete: unsafe fn(*mut WasmSignatureHashingTest),
    pub set_up: unsafe fn(*mut WasmSignatureHashingTest),
    pub tear_down: unsafe fn(*mut WasmSignatureHashingTest),
    pub test_body: unsafe fn(*mut WasmSignatureHashingTest),
    pub setup: unsafe fn(*mut WasmSignatureHashingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIGNATURE_HASHING_TEST_VTABLE: rt::Const<(rt::VTable<WasmSignatureHashingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmSignatureHashingTestVtable {
            destroy: WasmSignatureHashingTest::destroy,
            delete: |p0| unsafe {
                WasmSignatureHashingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTestSignatureHashingTest {
    pub base: WasmSignatureHashingTest,
}

impl WasmSignatureHashingTestSignatureHashingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let i = WASM_I32.to_value_type();
        let d = WASM_F64.to_value_type();
        let s = WASM_S128.to_value_type();
        let r = WASM_EXTERN_REF.base.to_value_type();
        // Some simple signatures.
        // These two have the same number of parameters, but need different
        // numbers of stack slots for them. Assume that no more than 8
        // untagged params can be passed in registers; the 9th must be on the
        // stack.
        // These platforms have separate SIMD registers and thus doesn't use a
        // slot.
        // V8_TARGET_RISCV32 || V8_TARGET_RISCV64
        // Same, but only relevant for 32-bit platforms.
        // --
        // V8_TARGET_ARCH_32_BIT
        // Same, but for returns. We only use 2 return registers.
        // These two have the same number of stack parameters, but some are
        // tagged.
        rt::scoped!(vector<usize, allocator<usize>>, distinct_hashes = vector::<usize, allocator<usize>>::from_initializer_list(initializer_list::of(&[/* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::<ValueType>::new(), initializer_list::<ValueType>::new()), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::of(&[i]), initializer_list::<ValueType>::new()), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::of(&[r]), initializer_list::<ValueType>::new()), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::<ValueType>::new(), initializer_list::of(&[i])), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::<ValueType>::new(), initializer_list::of(&[r])), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::of(&[d, d, d, d, d, d, d, d, d]), initializer_list::<ValueType>::new()), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::of(&[d, d, d, d, d, d, d, d, s]), initializer_list::<ValueType>::new()), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::<ValueType>::new(), initializer_list::of(&[d, d, d, d])), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::<ValueType>::new(), initializer_list::of(&[d, d, s, d])), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::of(&[i, i, i, i, i, i, i, i, i, i]), initializer_list::<ValueType>::new()), /* -- */ WasmSignatureHashingTest::h(this as *mut WasmSignatureHashingTest, initializer_list::of(&[i, i, i, i, i, i, i, i, i, r]), initializer_list::<ValueType>::new())])));
        let mut j: usize = 0;
        while j < vector::<usize, allocator<usize>>::size(&raw const distinct_hashes) {
            let mut k = j + 1;
            while k < vector::<usize, allocator<usize>>::size(&raw const distinct_hashes) {
                let hash_j = *vector::<usize, allocator<usize>>::index_mut(&raw mut distinct_hashes, j);
                let hash_k = *vector::<usize, allocator<usize>>::index_mut(&raw mut distinct_hashes, k);
                if hash_j == hash_k {
                    print_f(c"Hash collision for signatures %zu and %zu\n".as_ptr(), rt::va!(j, k));
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_usize(
                        &raw mut gtest_ar,
                        c"hash_j".as_ptr(),
                        c"hash_k".as_ptr(),
                        &raw const hash_j,
                        &raw const hash_k,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                                77,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                k += 1;
            }
            j += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SignatureHashing".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 26)).0, get_type_id_wasm_signature_hashing_test(), SuiteApiResolver::<WasmSignatureHashingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(), 26), SuiteApiResolver::<WasmSignatureHashingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(), 26), UniquePtrWasmSignatureHashingTestSignatureHashingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSignatureHashingTestSignatureHashingTest>, UniquePtrWasmSignatureHashingTestSignatureHashingTest>(TestFactoryImpl::<WasmSignatureHashingTestSignatureHashingTest>::new_wasm_signature_hashing_test_signature_hashing_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmSignatureHashingTestSignatureHashingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSignatureHashingTest::construct(this as *mut WasmSignatureHashingTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_SIGNATURE_HASHING_TEST_SIGNATURE_HASHING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSignatureHashingTest::destroy(this as *mut WasmSignatureHashingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTestSignatureHashingTestVtable {
    pub destroy: unsafe fn(*mut WasmSignatureHashingTestSignatureHashingTest),
    pub delete: unsafe fn(*mut WasmSignatureHashingTestSignatureHashingTest),
    pub set_up: unsafe fn(*mut WasmSignatureHashingTestSignatureHashingTest),
    pub tear_down: unsafe fn(*mut WasmSignatureHashingTestSignatureHashingTest),
    pub test_body: unsafe fn(*mut WasmSignatureHashingTestSignatureHashingTest),
    pub setup: unsafe fn(*mut WasmSignatureHashingTestSignatureHashingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIGNATURE_HASHING_TEST_SIGNATURE_HASHING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSignatureHashingTestSignatureHashingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSignatureHashingTestSignatureHashingTestVtable {
        destroy: WasmSignatureHashingTestSignatureHashingTest::destroy,
        delete: |p0| unsafe {
            WasmSignatureHashingTestSignatureHashingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSignatureHashingTestSignatureHashingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    pub base: WasmSignatureHashingTest,
}

impl WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test for https://crbug.com/513314150.
        let l = WASM_I64.to_value_type();
        let r = WASM_EXTERN_REF.base.to_value_type();
        let sig_a = WasmSignatureHashingTest::h(
            this as *mut WasmSignatureHashingTest,
            initializer_list::of(&[l, l, l, l, l, l, l]),
            initializer_list::<ValueType>::new(),
        );
        let sig_b = WasmSignatureHashingTest::h(
            this as *mut WasmSignatureHashingTest,
            initializer_list::of(&[l, l, l, l, l, l, l, r]),
            initializer_list::<ValueType>::new(),
        );
        // On ARM64, sigA has 1 untagged stack slot, padded to 2.
        // sigB has 1 untagged stack slot and 1 tagged stack slot (total 2).
        // The bug was that sigA's padding slot was counted as tagged.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"sigA".as_ptr(),
                c"sigB".as_ptr(),
                &raw const sig_a,
                &raw const sig_b,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<49>(
                        t.live(),
                        rt::literal(b"arm64 padding slot counted as tagged stack param\0"),
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_signature_hashing_test_no_padding_slot_collision_test_test_info() {
    *WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoPaddingSlotCollision".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 82)).0, get_type_id_wasm_signature_hashing_test(), SuiteApiResolver::<WasmSignatureHashingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(), 82), SuiteApiResolver::<WasmSignatureHashingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(), 82), UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmSignatureHashingTestNoPaddingSlotCollisionTest>, UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest>(TestFactoryImpl::<WasmSignatureHashingTestNoPaddingSlotCollisionTest>::new_wasm_signature_hashing_test_no_padding_slot_collision_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSignatureHashingTest::construct(this as *mut WasmSignatureHashingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSignatureHashingTest::destroy(this as *mut WasmSignatureHashingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTestNoPaddingSlotCollisionTestVtable {
    pub destroy: unsafe fn(*mut WasmSignatureHashingTestNoPaddingSlotCollisionTest),
    pub delete: unsafe fn(*mut WasmSignatureHashingTestNoPaddingSlotCollisionTest),
    pub set_up: unsafe fn(*mut WasmSignatureHashingTestNoPaddingSlotCollisionTest),
    pub tear_down: unsafe fn(*mut WasmSignatureHashingTestNoPaddingSlotCollisionTest),
    pub test_body: unsafe fn(*mut WasmSignatureHashingTestNoPaddingSlotCollisionTest),
    pub setup: unsafe fn(*mut WasmSignatureHashingTestNoPaddingSlotCollisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSignatureHashingTestNoPaddingSlotCollisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSignatureHashingTestNoPaddingSlotCollisionTestVtable {
        destroy: WasmSignatureHashingTestNoPaddingSlotCollisionTest::destroy,
        delete: |p0| unsafe {
            WasmSignatureHashingTestNoPaddingSlotCollisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmSignatureHashingTestNoPaddingSlotCollisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
