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
use crate::lib::string::basic_string;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::src::codegen::signature::Signature;
use crate::src::utils::utils::print_f;
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F64, WASM_I32, WASM_I64, WASM_S128};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_signature_hashing_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
}

impl WasmSignatureHashingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const WASM_SIGNATURE_HASHING_TEST_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WasmSignatureHashingTestZone".as_ptr());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const WASM_SIGNATURE_HASHING_TEST_VTABLE.0.0.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn h(
        this: *mut Self,
        params: initializer_list<ValueType>,
        returns: initializer_list<ValueType>,
    ) -> usize {
        let sig = Signature::<ValueType>::build::<Zone>(&raw mut (*this).zone, returns, params)
            as *const Signature<ValueType>;
        SignatureHasher::hash::<Signature<ValueType>>(sig)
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
        rt::object!(
            distinct_hashes =
                VectorElementOfImplCorpusTypeAllocator::construct_from_initializer_list(initializer_list::<usize> {
                    __begin: &[
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType>::new(),
                            initializer_list::<ValueType>::new()
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType> {
                                __begin: &[i] as *const [ValueType; 1] as *const ValueType,
                                __size: 1
                            },
                            initializer_list::<ValueType>::new()
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType> {
                                __begin: &[r] as *const [ValueType; 1] as *const ValueType,
                                __size: 1
                            },
                            initializer_list::<ValueType>::new()
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType>::new(),
                            initializer_list::<ValueType> {
                                __begin: &[i] as *const [ValueType; 1] as *const ValueType,
                                __size: 1
                            }
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType>::new(),
                            initializer_list::<ValueType> {
                                __begin: &[r] as *const [ValueType; 1] as *const ValueType,
                                __size: 1
                            }
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType> {
                                __begin: &[d, d, d, d, d, d, d, d, d] as *const [ValueType; 9] as *const ValueType,
                                __size: 9
                            },
                            initializer_list::<ValueType>::new()
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType> {
                                __begin: &[d, d, d, d, d, d, d, d, s] as *const [ValueType; 9] as *const ValueType,
                                __size: 9
                            },
                            initializer_list::<ValueType>::new()
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType>::new(),
                            initializer_list::<ValueType> {
                                __begin: &[d, d, d, d] as *const [ValueType; 4] as *const ValueType,
                                __size: 4
                            }
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType>::new(),
                            initializer_list::<ValueType> {
                                __begin: &[d, d, s, d] as *const [ValueType; 4] as *const ValueType,
                                __size: 4
                            }
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType> {
                                __begin: &[i, i, i, i, i, i, i, i, i, i] as *const [ValueType; 10] as *const ValueType,
                                __size: 10
                            },
                            initializer_list::<ValueType>::new()
                        ),
                        /* -- */
                        WasmSignatureHashingTest::h(
                            this as *mut WasmSignatureHashingTest,
                            initializer_list::<ValueType> {
                                __begin: &[i, i, i, i, i, i, i, i, i, r] as *const [ValueType; 10] as *const ValueType,
                                __size: 10
                            },
                            initializer_list::<ValueType>::new()
                        )
                    ] as *const [usize; 11] as *const usize,
                    __size: 11
                })
        );
        let mut j: usize = 0;
        while j < VectorElementOfImplCorpusTypeAllocator::size(distinct_hashes) {
            let mut k = j + 1;
            while k < VectorElementOfImplCorpusTypeAllocator::size(distinct_hashes) {
                let hash_j = *VectorElementOfImplCorpusTypeAllocator::index(distinct_hashes, j);
                let hash_k = *VectorElementOfImplCorpusTypeAllocator::index(distinct_hashes, k);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSignatureHashingTestSignatureHashingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignatureHashing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_wasm_signature_hashing_test(),
            SuiteApiResolver::<WasmSignatureHashingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<WasmSignatureHashingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrWasmSignatureHashingTestSignatureHashingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSignatureHashingTestSignatureHashingTest>>(TestFactoryImplVtable::<WasmSignatureHashingTestSignatureHashingTest>::new_wasm_signature_hashing_test_signature_hashing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSignatureHashingTestSignatureHashingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSignatureHashingTest::construct(this as *mut WasmSignatureHashingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIGNATURE_HASHING_TEST_SIGNATURE_HASHING_TEST_VTABLE.0.0.slots as *const rt::Table;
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
            initializer_list::<ValueType> {
                __begin: &[l, l, l, l, l, l, l] as *const [ValueType; 7] as *const ValueType,
                __size: 7,
            },
            initializer_list::<ValueType>::new(),
        );
        let sig_b = WasmSignatureHashingTest::h(
            this as *mut WasmSignatureHashingTest,
            initializer_list::<ValueType> {
                __begin: &[l, l, l, l, l, l, l, r] as *const [ValueType; 8] as *const ValueType,
                __size: 8,
            },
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoPaddingSlotCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_wasm_signature_hashing_test(),
            SuiteApiResolver::<WasmSignatureHashingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WasmSignatureHashingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSignatureHashingTestNoPaddingSlotCollisionTest>>(TestFactoryImplVtable::<WasmSignatureHashingTestNoPaddingSlotCollisionTest>::new_wasm_signature_hashing_test_no_padding_slot_collision_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSignatureHashingTest::construct(this as *mut WasmSignatureHashingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
