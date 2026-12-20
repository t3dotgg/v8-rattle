// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/signature-hashing-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::initializer_list::{initializer_list_ValueType, initializer_list_usize};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::value_type::{ValueType, kWasmExternRef, kWasmF64, kWasmI32, kWasmI64, kWasmS128};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_1529, make_unique_649e, unique_ptr_3171, unique_ptr_34c6,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmSignatureHashingTest, SuiteApiResolver_WasmSignatureHashingTest,
};
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest {
    pub base: TestWithPlatform,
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
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WasmSignatureHashingTest_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WasmSignatureHashingTestZone".as_ptr());
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmSignatureHashingTest_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn H(this: *mut Self, params: initializer_list_ValueType, returns: initializer_list_ValueType) -> usize {
        let sig = FunctionSig::Build_Zone(&raw mut (*this).zone_, returns, params) as *const FunctionSig;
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
        let i: ValueType = kWasmI32.to_ValueType();
        let l: ValueType = kWasmI64.to_ValueType();
        let d: ValueType = kWasmF64.to_ValueType();
        let s: ValueType = kWasmS128.to_ValueType();
        let r: ValueType = kWasmExternRef.base.to_ValueType();
        let mut distinct_hashes = rt::room!(vector_usize);
        vector_usize::ctor_initializer_list_usize(
            &raw mut distinct_hashes,
            initializer_list_usize {
                __begin_: &[
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType::new(),
                        initializer_list_ValueType::new(),
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType {
                            __begin_: &[i] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                        initializer_list_ValueType::new(),
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType {
                            __begin_: &[r] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                        initializer_list_ValueType::new(),
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType::new(),
                        initializer_list_ValueType {
                            __begin_: &[i] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType::new(),
                        initializer_list_ValueType {
                            __begin_: &[r] as *const [ValueType; 1] as *const ValueType,
                            __size_: 1,
                        },
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType {
                            __begin_: &[d, d, d, d, d, d, d, d, d] as *const [ValueType; 9] as *const ValueType,
                            __size_: 9,
                        },
                        initializer_list_ValueType::new(),
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType {
                            __begin_: &[d, d, d, d, d, d, d, d, s] as *const [ValueType; 9] as *const ValueType,
                            __size_: 9,
                        },
                        initializer_list_ValueType::new(),
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType::new(),
                        initializer_list_ValueType {
                            __begin_: &[d, d, d, d] as *const [ValueType; 4] as *const ValueType,
                            __size_: 4,
                        },
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType::new(),
                        initializer_list_ValueType {
                            __begin_: &[d, d, s, d] as *const [ValueType; 4] as *const ValueType,
                            __size_: 4,
                        },
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType {
                            __begin_: &[i, i, i, i, i, i, i, i, i, i] as *const [ValueType; 10] as *const ValueType,
                            __size_: 10,
                        },
                        initializer_list_ValueType::new(),
                    ),
                    WasmSignatureHashingTest::H(
                        this as *mut WasmSignatureHashingTest,
                        initializer_list_ValueType {
                            __begin_: &[i, i, i, i, i, i, i, i, i, r] as *const [ValueType; 10] as *const ValueType,
                            __size_: 10,
                        },
                        initializer_list_ValueType::new(),
                    ),
                ] as *const [usize; 11] as *const usize,
                __size_: 11,
            },
        );
        let _distinct_hashes = rt::guard(&raw mut distinct_hashes);
        let mut j: usize = 0;
        while j < vector_usize::__Cr_size_const_9a6d6(&raw const distinct_hashes) {
            let mut k: usize = j.wrapping_add(1);
            while k < vector_usize::__Cr_size_const_9a6d6(&raw const distinct_hashes) {
                let hash_j = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut distinct_hashes, j);
                let hash_k = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut distinct_hashes, k);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3171);
        string::ctor_0(t_1.p(), c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignatureHashing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_WasmSignatureHashingTest(),
            SuiteApiResolver_WasmSignatureHashingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver_WasmSignatureHashingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_3171::release({
                *t_4.p() = make_unique_649e();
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
        let l: ValueType = kWasmI64.to_ValueType();
        let r: ValueType = kWasmExternRef.base.to_ValueType();
        let sigA = WasmSignatureHashingTest::H(
            this as *mut WasmSignatureHashingTest,
            initializer_list_ValueType {
                __begin_: &[l, l, l, l, l, l, l] as *const [ValueType; 7] as *const ValueType,
                __size_: 7,
            },
            initializer_list_ValueType::new(),
        );
        let sigB = WasmSignatureHashingTest::H(
            this as *mut WasmSignatureHashingTest,
            initializer_list_ValueType {
                __begin_: &[l, l, l, l, l, l, l, r] as *const [ValueType; 8] as *const ValueType,
                __size_: 8,
            },
            initializer_list_ValueType::new(),
        );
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
                    let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_72168(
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34c6);
        string::ctor_0(t_1.p(), c"WasmSignatureHashingTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoPaddingSlotCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_WasmSignatureHashingTest(),
            SuiteApiResolver_WasmSignatureHashingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver_WasmSignatureHashingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/signature-hashing-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_34c6::release({
                *t_4.p() = make_unique_1529();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSignatureHashingTest_NoPaddingSlotCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSignatureHashingTest::dtor(this as *mut WasmSignatureHashingTest); }
}
