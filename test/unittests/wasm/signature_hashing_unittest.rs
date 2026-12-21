// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/signature-hashing-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest, UniquePtrWasmSignatureHashingTestSignatureHashingTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::utils::utils::printf;
use crate::src::wasm::signature_hashing::SignatureHasher;
use crate::src::wasm::value_type::{ValueType, WASM_EXTERN_REF, WASM_F64, WASM_I32, WASM_I64, WASM_S128};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_signature_hashing_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_ne_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTest {
    pub base: TestWithPlatform,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
}

rt::derives!(WasmSignatureHashingTest, base: TestWithPlatform);

impl WasmSignatureHashingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_SIGNATURE_HASHING_TEST_VTABLE));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WasmSignatureHashingTestZone".p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_SIGNATURE_HASHING_TEST_VTABLE));
        self.zone.destroy();
        self.allocator.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn h(&self, params: initializer_list<ValueType>, returns: initializer_list<ValueType>) -> usize {
        let sig = FunctionSig::build(self.zone.p(), returns, params);
        SignatureHasher::hash(sig)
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
        type_info: ptr::null(),
        slots: WasmSignatureHashingTestVtable {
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
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSignatureHashingTestSignatureHashingTest {
    pub base: WasmSignatureHashingTest,
}

rt::derives!(WasmSignatureHashingTestSignatureHashingTest, base: WasmSignatureHashingTest);

impl WasmSignatureHashingTestSignatureHashingTest {
    pub unsafe fn test_body(&self) {
        let i = WASM_I32.to_value_type();
        let d = WASM_F64.to_value_type();
        let s = WASM_S128.to_value_type();
        let r = WASM_EXTERN_REF.to_value_type();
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
        rt::scoped!(vector<usize, allocator<usize>>, distinct_hashes = vector::from_initializer_list(initializer_list::of(&[/* -- */ self.h(initializer_list::new(), initializer_list::new()), /* -- */ self.h(initializer_list::of(&[i]), initializer_list::new()), /* -- */ self.h(initializer_list::of(&[r]), initializer_list::new()), /* -- */ self.h(initializer_list::new(), initializer_list::of(&[i])), /* -- */ self.h(initializer_list::new(), initializer_list::of(&[r])), /* -- */ self.h(initializer_list::of(&[d, d, d, d, d, d, d, d, d]), initializer_list::new()), /* -- */ self.h(initializer_list::of(&[d, d, d, d, d, d, d, d, s]), initializer_list::new()), /* -- */ self.h(initializer_list::new(), initializer_list::of(&[d, d, d, d])), /* -- */ self.h(initializer_list::new(), initializer_list::of(&[d, d, s, d])), /* -- */ self.h(initializer_list::of(&[i, i, i, i, i, i, i, i, i, i]), initializer_list::new()), /* -- */ self.h(initializer_list::of(&[i, i, i, i, i, i, i, i, i, r]), initializer_list::new())])));
        let mut j: usize = 0;
        while j < distinct_hashes.size() {
            let mut k = j + 1;
            while k < distinct_hashes.size() {
                {
                    let hash_j = *distinct_hashes.index_mut(j);
                    let hash_k = *distinct_hashes.index_mut(k);
                    if hash_j == hash_k {
                        printf(c"Hash collision for signatures %zu and %zu\n".p(), rt::va!(j, k));
                    }
                    expect_ne_5!(
                        hash_j.p(),
                        hash_k.p(),
                        c"hash_j",
                        c"hash_k",
                        c"../../test/unittests/wasm/signature-hashing-unittest.cc",
                        77
                    );
                }
                k += 1;
            }
            j += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSignatureHashingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SignatureHashing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_wasm_signature_hashing_test(), SuiteApiResolver::<WasmSignatureHashingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(), 26), SuiteApiResolver::<WasmSignatureHashingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSignatureHashingTestSignatureHashingTest>(TestFactoryImpl::<WasmSignatureHashingTestSignatureHashingTest>::new_wasm_signature_hashing_test_signature_hashing_test())).0).release().cast())
    };
}

impl WasmSignatureHashingTestSignatureHashingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSignatureHashingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIGNATURE_HASHING_TEST_SIGNATURE_HASHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSignatureHashingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSignatureHashingTestSignatureHashingTestVtable {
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
pub struct WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    pub base: WasmSignatureHashingTest,
}

rt::derives!(WasmSignatureHashingTestNoPaddingSlotCollisionTest, base: WasmSignatureHashingTest);

impl WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    pub unsafe fn test_body(&self) {
        // Regression test for https://crbug.com/513314150.
        let l = WASM_I64.to_value_type();
        let r = WASM_EXTERN_REF.to_value_type();
        let sig_a = self.h(initializer_list::of(&[l, l, l, l, l, l, l]), initializer_list::new());
        let sig_b = self.h(initializer_list::of(&[l, l, l, l, l, l, l, r]), initializer_list::new());
        // On ARM64, sigA has 1 untagged stack slot, padded to 2.
        // sigB has 1 untagged stack slot and 1 tagged stack slot (total 2).
        // The bug was that sigA's padding slot was counted as tagged.
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_usize(c"sigA".p(), c"sigB".p(), sig_a.p(), sig_b.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            let a = t.shl_i8_array::<49>(Ptr::new(rt::literal(b"arm64 padding slot counted as tagged stack param\0")));
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(),
                    91,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(a);
        }
    }
}

pub static WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_signature_hashing_test_no_padding_slot_collision_test_test_info() {
    *WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSignatureHashingTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoPaddingSlotCollision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_wasm_signature_hashing_test(), SuiteApiResolver::<WasmSignatureHashingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(), 82), SuiteApiResolver::<WasmSignatureHashingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/signature-hashing-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSignatureHashingTestNoPaddingSlotCollisionTest>(TestFactoryImpl::<WasmSignatureHashingTestNoPaddingSlotCollisionTest>::new_wasm_signature_hashing_test_no_padding_slot_collision_test())).0).release().cast())
    };
}

impl WasmSignatureHashingTestNoPaddingSlotCollisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSignatureHashingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIGNATURE_HASHING_TEST_NO_PADDING_SLOT_COLLISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSignatureHashingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSignatureHashingTestNoPaddingSlotCollisionTestVtable {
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
