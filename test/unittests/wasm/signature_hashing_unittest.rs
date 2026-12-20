// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/signature-hashing-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_3171, unique_ptr_34c6};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::codegen::signature::Signature;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::value_type::{ValueType, kWasmExternRef, kWasmF64, kWasmI32, kWasmI64, kWasmS128};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmSignatureHashingTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest_vtable {
    pub destroy: unsafe fn(*mut WasmSignatureHashingTest),
    pub delete: unsafe fn(*mut WasmSignatureHashingTest),
    pub SetUp: unsafe fn(*mut WasmSignatureHashingTest),
    pub TearDown: unsafe fn(*mut WasmSignatureHashingTest),
    pub TestBody: unsafe fn(*mut WasmSignatureHashingTest),
    pub Setup: unsafe fn(*mut WasmSignatureHashingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSignatureHashingTest_VTABLE: rt::Const<(rt::VTable<WasmSignatureHashingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmSignatureHashingTest_vtable {
            destroy: WasmSignatureHashingTest::dtor,
            delete: |p0| unsafe {
                WasmSignatureHashingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmSignatureHashingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WasmSignatureHashingTest_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WasmSignatureHashingTestZone".as_ptr());
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmSignatureHashingTest_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn H(
        this: *mut Self,
        params: initializer_list<ValueType>,
        returns: initializer_list<ValueType>,
    ) -> usize {
        let sig =
            Signature::<ValueType>::Build_Zone(&raw mut (*this).zone_, returns, params) as *const Signature<ValueType>;
        SignatureHasher::Hash_FunctionSig(sig)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest_SignatureHashing_Test {
    pub base: WasmSignatureHashingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest_SignatureHashing_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSignatureHashingTest_SignatureHashing_Test),
    pub delete: unsafe fn(*mut WasmSignatureHashingTest_SignatureHashing_Test),
    pub SetUp: unsafe fn(*mut WasmSignatureHashingTest_SignatureHashing_Test),
    pub TearDown: unsafe fn(*mut WasmSignatureHashingTest_SignatureHashing_Test),
    pub TestBody: unsafe fn(*mut WasmSignatureHashingTest_SignatureHashing_Test),
    pub Setup:
        unsafe fn(*mut WasmSignatureHashingTest_SignatureHashing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSignatureHashingTest_SignatureHashing_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSignatureHashingTest_SignatureHashing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSignatureHashingTest_SignatureHashing_Test_vtable {
        destroy: WasmSignatureHashingTest_SignatureHashing_Test::dtor,
        delete: |p0| unsafe {
            WasmSignatureHashingTest_SignatureHashing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSignatureHashingTest_SignatureHashing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSignatureHashingTest_SignatureHashing_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let i = kWasmI32.to_ValueType();
        let d = kWasmF64.to_ValueType();
        let s = kWasmS128.to_ValueType();
        let r = kWasmExternRef.base.to_ValueType();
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
        rt::local!(distinct_hashes, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
            distinct_hashes,
            initializer_list::<usize> {
                __begin_: &[
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType>::new(),
                        initializer_list::<ValueType>::new(),
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType> {
                            __begin_: &[i] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                        initializer_list::<ValueType>::new(),
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType> {
                            __begin_: &[r] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                        initializer_list::<ValueType>::new(),
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType>::new(),
                        initializer_list::<ValueType> {
                            __begin_: &[i] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType>::new(),
                        initializer_list::<ValueType> {
                            __begin_: &[r] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType> {
                            __begin_: &[d, d, d, d, d, d, d, d, d] as *const [ValueType; 9] as *const ValueType,
                            __size_: 9,
                        },
                        initializer_list::<ValueType>::new(),
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType> {
                            __begin_: &[d, d, d, d, d, d, d, d, s] as *const [ValueType; 9] as *const ValueType,
                            __size_: 9,
                        },
                        initializer_list::<ValueType>::new(),
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType>::new(),
                        initializer_list::<ValueType> {
                            __begin_: &[d, d, d, d] as *const [ValueType; 4] as *const ValueType,
                            __size_: 4,
                        },
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType>::new(),
                        initializer_list::<ValueType> {
                            __begin_: &[d, d, s, d] as *const [ValueType; 4] as *const ValueType,
                            __size_: 4,
                        },
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType> {
                            __begin_: &[i, i, i, i, i, i, i, i, i, i] as *const [ValueType; 10] as *const ValueType,
                            __size_: 10,
                        },
                        initializer_list::<ValueType>::new(),
                    ),
                    /* -- */
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list::<ValueType> {
                            __begin_: &[i, i, i, i, i, i, i, i, i, r] as *const [ValueType; 10] as *const ValueType,
                            __size_: 10,
                        },
                        initializer_list::<ValueType>::new(),
                    ),
                ] as *const [usize; 11] as *const usize,
                __size_: 11,
            },
        );
        let _distinct_hashes = rt::guard(distinct_hashes);
        let mut j: usize = 0;
        while j < vector_ElementOfImplCorpusType::size(distinct_hashes) {
            let mut k = j.wrapping_add(1);
            while k < vector_ElementOfImplCorpusType::size(distinct_hashes) {
                let hash_j = *vector_ElementOfImplCorpusType::op_index(distinct_hashes, j);
                let hash_k = *vector_ElementOfImplCorpusType::op_index(distinct_hashes, k);
                if hash_j == hash_k {
                    PrintF(c"Hash collision for signatures %zu and %zu\n".as_ptr(), rt::va!(j, k));
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                        &raw mut gtest_ar,
                        c"hash_j".as_ptr(),
                        c"hash_k".as_ptr(),
                        &raw const hash_j,
                        &raw const hash_k,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                                77,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                k = k.wrapping_add(1);
            }
            j = j.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSignatureHashingTest::ctor(this as *mut WasmSignatureHashingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSignatureHashingTest_SignatureHashing_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSignatureHashingTest_SignatureHashing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSignatureHashingTest_SignatureHashing_Test_test_info_() {
    *WasmSignatureHashingTest_SignatureHashing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3171);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignatureHashing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSignatureHashingTest(),
            SuiteApiResolver::<WasmSignatureHashingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<WasmSignatureHashingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_3171::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSignatureHashingTest_SignatureHashing_Test>>(
                    TestFactoryImpl::<WasmSignatureHashingTest_SignatureHashing_Test>::internal_new_9e6a2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSignatureHashingTest_SignatureHashing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSignatureHashingTest::dtor(this as *mut WasmSignatureHashingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest_NoPaddingSlotCollision_Test {
    pub base: WasmSignatureHashingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest_NoPaddingSlotCollision_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSignatureHashingTest_NoPaddingSlotCollision_Test),
    pub delete: unsafe fn(*mut WasmSignatureHashingTest_NoPaddingSlotCollision_Test),
    pub SetUp: unsafe fn(*mut WasmSignatureHashingTest_NoPaddingSlotCollision_Test),
    pub TearDown: unsafe fn(*mut WasmSignatureHashingTest_NoPaddingSlotCollision_Test),
    pub TestBody: unsafe fn(*mut WasmSignatureHashingTest_NoPaddingSlotCollision_Test),
    pub Setup:
        unsafe fn(*mut WasmSignatureHashingTest_NoPaddingSlotCollision_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSignatureHashingTest_NoPaddingSlotCollision_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSignatureHashingTest_NoPaddingSlotCollision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSignatureHashingTest_NoPaddingSlotCollision_Test_vtable {
        destroy: WasmSignatureHashingTest_NoPaddingSlotCollision_Test::dtor,
        delete: |p0| unsafe {
            WasmSignatureHashingTest_NoPaddingSlotCollision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmSignatureHashingTest_NoPaddingSlotCollision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSignatureHashingTest_NoPaddingSlotCollision_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test for https://crbug.com/513314150.
        let l = kWasmI64.to_ValueType();
        let r = kWasmExternRef.base.to_ValueType();
        let sigA = WasmSignatureHashingTest::H(
            this as *mut WasmSignatureHashingTest,
            initializer_list::<ValueType> {
                __begin_: &[l, l, l, l, l, l, l] as *const [ValueType; 7] as *const ValueType,
                __size_: 7,
            },
            initializer_list::<ValueType>::new(),
        );
        let sigB = WasmSignatureHashingTest::H(
            this as *mut WasmSignatureHashingTest,
            initializer_list::<ValueType> {
                __begin_: &[l, l, l, l, l, l, l, r] as *const [ValueType; 8] as *const ValueType,
                __size_: 8,
            },
            initializer_list::<ValueType>::new(),
        );
        // On ARM64, sigA has 1 untagged stack slot, padded to 2.
        // sigB has 1 untagged stack slot and 1 tagged stack slot (total 2).
        // The bug was that sigA's padding slot was counted as tagged.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"sigA".as_ptr(),
                c"sigB".as_ptr(),
                &raw const sigA,
                &raw const sigB,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_i8_array_ref::<49>(
                        t_1.live(),
                        c"arm64 padding slot counted as tagged stack param".as_ptr() as *const [i8; 49],
                    ) as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSignatureHashingTest::ctor(this as *mut WasmSignatureHashingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSignatureHashingTest_NoPaddingSlotCollision_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSignatureHashingTest_NoPaddingSlotCollision_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSignatureHashingTest_NoPaddingSlotCollision_Test_test_info_() {
    *WasmSignatureHashingTest_NoPaddingSlotCollision_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoPaddingSlotCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSignatureHashingTest(),
            SuiteApiResolver::<WasmSignatureHashingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WasmSignatureHashingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_34c6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSignatureHashingTest_NoPaddingSlotCollision_Test>>(
                    TestFactoryImpl::<WasmSignatureHashingTest_NoPaddingSlotCollision_Test>::internal_new_af919(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSignatureHashingTest_NoPaddingSlotCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSignatureHashingTest::dtor(this as *mut WasmSignatureHashingTest); }
}
