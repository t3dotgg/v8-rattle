// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrReducerTestDontShareTaggedBitcastsWithLoopTest, UniquePtrReducerTestShareTaggedBitcastsUntilGCTest,
    UniquePtrReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest,
    UniquePtrReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest,
    UniquePtrReducerTestSimplifyAtomicStoreUnencodableOffsetTest, allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
    AssemblerOpInterfaceValueNumberingReducer, AssemblerOpInterfaceVariableReducer, ConditionWithHint,
    ControlFlowHelperIfStateVariableReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{OptionalOpIndex, V, Word32};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, Opcode};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{Call, ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerLoadStoreSimplificationReducer, AssemblerValueNumberingReducer,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_reducer_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest {
    pub base: ReducerTest,
}

rt::derives!(ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest, base: ReducerTest);

impl ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure>(
                2,
                Ptr::to(&mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Store)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kStore)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            198
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::WordBinop)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kWordBinop)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            199
        );
        test.run::<AssemblerLoadStoreSimplificationReducer, LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Store)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kStore)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            203
        );
        expect_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::WordBinop)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kWordBinop)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            204
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimplifyAtomicStoreTaggedBaseZeroOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 187), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest>(TestFactoryImpl::<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest>::new_reducer_test_simplify_atomic_store_tagged_base_zero_offset_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let tagged_base = asm.get_parameter::<Object>(0).base;
        let index = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr(asm.get_parameter::<Object>(1))
            .base;
        let value = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_constant_i32(42)
            .base;
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .store_optional_op_index_atomic_memory_order(
                tagged_base,
                OptionalOpIndex::from_op_index(index),
                value,
                LoadOpKind::tagged_base().atomic(),
                MemoryRepresentation::int32(),
                WriteBarrierKind::NoWriteBarrier,
                optional_2::from_value(atomic_memory_order::SEQ_CST),
                0,
                0,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(tagged_base);
    }
}

impl ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_TAGGED_BASE_ZERO_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub delete: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub set_up: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub tear_down: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub test_body: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub setup:
        unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_TAGGED_BASE_ZERO_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest {
    pub base: ReducerTest,
}

rt::derives!(ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest, base: ReducerTest);

impl ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure>(
                2,
                Ptr::to(&mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Store)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kStore)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            218
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::WordBinop)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kWordBinop)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            219
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Shift)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kShift)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            220
        );
        test.run::<AssemblerLoadStoreSimplificationReducer, LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Store)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kStore)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            224
        );
        expect_eq!(
            Ptr::to(&mut test.count_op(Opcode::WordBinop)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kWordBinop)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            225
        );
        expect_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Shift)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kShift)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            226
        );
    }
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_reducer_test_simplify_atomic_store_scaled_index_and_offset_test_test_info() {
    *REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimplifyAtomicStoreScaledIndexAndOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 207), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest>(TestFactoryImpl::<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest>::new_reducer_test_simplify_atomic_store_scaled_index_and_offset_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let raw_base = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr(asm.get_parameter::<Object>(0))
            .base;
        let index = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr(asm.get_parameter::<Object>(1))
            .base;
        let value = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_constant_i32(42)
            .base;
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .store_optional_op_index_atomic_memory_order(
                raw_base,
                OptionalOpIndex::from_op_index(index),
                value,
                LoadOpKind::raw_aligned().atomic(),
                MemoryRepresentation::int32(),
                WriteBarrierKind::NoWriteBarrier,
                optional_2::from_value(atomic_memory_order::SEQ_CST),
                16,
                2,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .return_(asm.get_parameter::<Object>(0).base);
    }
}

impl ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub delete: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub set_up: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub tear_down: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub test_body: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub setup:
        unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreUnencodableOffsetTest {
    pub base: ReducerTest,
}

rt::derives!(ReducerTestSimplifyAtomicStoreUnencodableOffsetTest, base: ReducerTest);

impl ReducerTestSimplifyAtomicStoreUnencodableOffsetTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure>(
                2,
                Ptr::to(&mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Store)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kStore)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            241
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::WordBinop)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kWordBinop)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            242
        );
        test.run::<AssemblerLoadStoreSimplificationReducer, LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Store)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kStore)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            246
        );
        expect_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::WordBinop)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kWordBinop)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            247
        );
    }
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_reducer_test_simplify_atomic_store_unencodable_offset_test_test_info() {
    *REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimplifyAtomicStoreUnencodableOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 229), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrReducerTestSimplifyAtomicStoreUnencodableOffsetTest>(TestFactoryImpl::<ReducerTestSimplifyAtomicStoreUnencodableOffsetTest>::new_reducer_test_simplify_atomic_store_unencodable_offset_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let raw_base = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr(asm.get_parameter::<Object>(0))
            .base;
        let index = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .bitcast_tagged_to_word_ptr(asm.get_parameter::<Object>(1))
            .base;
        let value = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_constant_i32(42)
            .base;
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .store_optional_op_index_atomic_memory_order(
                raw_base,
                OptionalOpIndex::from_op_index(index),
                value,
                LoadOpKind::raw_aligned().atomic(),
                MemoryRepresentation::int32(),
                WriteBarrierKind::NoWriteBarrier,
                optional_2::from_value(atomic_memory_order::SEQ_CST),
                i32::MIN,
                0,
                false,
                TRUSTED_POINTER_NULL_TAG,
            );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .return_(asm.get_parameter::<Object>(0).base);
    }
}

impl ReducerTestSimplifyAtomicStoreUnencodableOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreUnencodableOffsetTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub delete: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub set_up: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub tear_down: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub test_body: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub setup:
        unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerTestSimplifyAtomicStoreUnencodableOffsetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// An object that was cast to a word keeps this address until the next GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTest {
    pub base: ReducerTest,
}

rt::derives!(ReducerTestShareTaggedBitcastsUntilGCTest, base: ReducerTest);

impl ReducerTestShareTaggedBitcastsUntilGCTest {
    pub unsafe fn test_body(&self) {
        // Writes to the object's address, then what {between} returns to it again.
        let count_bitcasts = ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_8 { this_: self.p() };
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_bitcasts.call(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_2 { _empty: 0 })),
            u32,
            usize,
            c"1u",
            c"count_bitcasts([](auto& Asm, V<String> string) { return Asm(). Word32Constant(2); })",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            272
        );
        expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut count_bitcasts.call(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_3 { _empty: 0 })), u32, usize, c"2u", c"count_bitcasts([](auto& Asm, V<String> string) { Asm(). MajorGCForCompilerTesting(); return Asm(). Word32Constant(2); })", c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc", 276);
        // After a branch, it matters if one of the ways can start a GC.
        expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut count_bitcasts.call(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_4 { _empty: 0 })), u32, usize, c"1u", c"count_bitcasts([](auto& Asm, V<String> string) { _Pragma(\"GCC diagnostic push\") _Pragma(\"GCC diagnostic ignored \\\"-Wshadow\\\"\") if (typename std::decay_t<decltype(Asm())>::ControlFlowHelper_IfState state; false) {} _Pragma(\"GCC diagnostic push\") _Pragma(\"GCC diagnostic ignored \\\"-Wdangling-else\\\"\") else _Pragma( \"GCC diagnostic pop\") for (int iteration = 0, bound = false; iteration < 3; (bound ? Asm().ControlFlowHelper_FinishIfBlock(&state) : (void)0), bound = false, iteration++) _Pragma(\"GCC diagnostic pop\") if (iteration == 2) { Asm().ControlFlowHelper_EndIf(&state); } _Pragma(\"GCC diagnostic push\") _Pragma(\"GCC diagnostic ignored \\\"-Wdangling-else\\\"\") else _Pragma( \"GCC diagnostic pop\") if ( iteration == 0 && (bound = Asm().ControlFlowHelper_BindIf(Asm(). IsSmi(string), &state))) { Asm(). StoreOffHeap(Asm(). IntPtrConstant(8), Asm(). Word32Constant(3), MemoryRepresentation::Uint8()); } return Asm(). Word32Constant(2); })", c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc", 285);
        expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut count_bitcasts.call(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_5 { _empty: 0 })), u32, usize, c"2u", c"count_bitcasts([](auto& Asm, V<String> string) { _Pragma(\"GCC diagnostic push\") _Pragma(\"GCC diagnostic ignored \\\"-Wshadow\\\"\") if (typename std::decay_t<decltype(Asm())>::ControlFlowHelper_IfState state; false) {} _Pragma(\"GCC diagnostic push\") _Pragma(\"GCC diagnostic ignored \\\"-Wdangling-else\\\"\") else _Pragma( \"GCC diagnostic pop\") for (int iteration = 0, bound = false; iteration < 3; (bound ? Asm().ControlFlowHelper_FinishIfBlock(&state) : (void)0), bound = false, iteration++) _Pragma(\"GCC diagnostic pop\") if (iteration == 2) { Asm().ControlFlowHelper_EndIf(&state); } _Pragma(\"GCC diagnostic push\") _Pragma(\"GCC diagnostic ignored \\\"-Wdangling-else\\\"\") else _Pragma( \"GCC diagnostic pop\") if ( iteration == 0 && (bound = Asm().ControlFlowHelper_BindIf(Asm(). IsSmi(string), &state))) { Asm(). MajorGCForCompilerTesting(); } return Asm(). Word32Constant(2); })", c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc", 291);
        // These don't say in their effects that they can start a GC once they are
        // lowered: a string gets flattened.
        expect_eq!(Ptr::to(&mut 2), Ptr::to(&mut count_bitcasts.call(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_6 { _empty: 0 })), u32, usize, c"2u", c"count_bitcasts([](auto& Asm, V<String> string) { return Asm(). StringCharCodeAt(string, Asm(). WordPtrConstant(0)); })", c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc", 297);
        expect_eq_2!(Ptr::to(&mut 2), Ptr::to(&mut count_bitcasts.call(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_7 { _empty: 0 })), u32, usize, c"2u", c"count_bitcasts([](auto& Asm, V<String> string) { Asm(). Retain(Asm(). StringAsWtf16(string)); return Asm(). Word32Constant(2); })", c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc", 302);
    }
}

pub static REDUCER_TEST_SHARE_TAGGED_BITCASTS_UNTIL_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_reducer_test_share_tagged_bitcasts_until_gc_test_test_info() {
    *REDUCER_TEST_SHARE_TAGGED_BITCASTS_UNTIL_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShareTaggedBitcastsUntilGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 253), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrReducerTestShareTaggedBitcastsUntilGCTest>(TestFactoryImpl::<ReducerTestShareTaggedBitcastsUntilGCTest>::new_reducer_test_share_tagged_bitcasts_until_gc_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_8 {
    pub this_: Ptr<ReducerTestShareTaggedBitcastsUntilGCTest>,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_8 {
    #[inline]
    pub unsafe fn call<between_auto: Copy>(&self, mut between: between_auto) -> usize
    where
        ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<between_auto>: Call,
    {
        rt::object!(
            TestInstance,
            test =
                self.this_.create_from_graph::<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<between_auto>>(
                    1,
                    Ptr::to(&mut ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure::<between_auto> {
                        between: between.p()
                    })
                )
        );
        expect_eq!(
            Ptr::to(&mut test.count_op(Opcode::TaggedBitcast)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kTaggedBitcast)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            265
        );
        test.run::<AssemblerValueNumberingReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>();
        test.count_op(Opcode::TaggedBitcast)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<between_auto> {
    pub between: Ptr<between_auto>,
}

impl
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_2>
{
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let value = self.between.call(asm, V::cast(object));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            value.base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

impl
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_3>
{
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let value = self.between.call(asm, V::cast(object));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            value.base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

impl
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_4>
{
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let value = self.between.call(asm, V::cast(object));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            value.base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

impl
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_5>
{
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let value = self.between.call(asm, V::cast(object));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            value.base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

impl
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_6>
{
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let value = self.between.call(asm, V::cast(object));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            value.base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

impl
    ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_7>
{
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let value = self.between.call(asm, V::cast(object));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            value.base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>, string: V<String>) -> V<Word32> {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>, string: V<String>) -> V<Word32> {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).major_gc_for_compiler_testing();
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_4 {
    pub _empty: u8,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>, string: V<String>) -> V<Word32> {
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .is_smi(V::<Object>::from_v_string(string)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .int_ptr_constant(8)
                        .base,
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .word32_constant_i32(3)
                        .base,
                    MemoryRepresentation::uint8(),
                    0,
                );
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_5 {
    pub _empty: u8,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>, string: V<String>) -> V<Word32> {
        {
            let mut state = rt::room!(ControlFlowHelperIfStateVariableReducer);
            if rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                            .is_smi(V::<Object>::from_v_string(string)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .major_gc_for_compiler_testing();
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_6 {
    pub _empty: u8,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_6 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>, string: V<String>) -> V<Word32> {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).string_char_code_at(
            string,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word_ptr_constant(0),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_7 {
    pub _empty: u8,
}

impl ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_7 {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>, string: V<String>) -> V<Word32> {
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).retain(V::from_v_string(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).string_as_wtf16(string),
        ));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(2)
    }
}

impl ReducerTestShareTaggedBitcastsUntilGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUCER_TEST_SHARE_TAGGED_BITCASTS_UNTIL_GC_TEST_VTABLE));
        // An object that was cast to a word keeps this address until the next GC.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestShareTaggedBitcastsUntilGCTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestShareTaggedBitcastsUntilGCTest),
    pub delete: unsafe fn(*mut ReducerTestShareTaggedBitcastsUntilGCTest),
    pub set_up: unsafe fn(*mut ReducerTestShareTaggedBitcastsUntilGCTest),
    pub tear_down: unsafe fn(*mut ReducerTestShareTaggedBitcastsUntilGCTest),
    pub test_body: unsafe fn(*mut ReducerTestShareTaggedBitcastsUntilGCTest),
    pub setup: unsafe fn(*mut ReducerTestShareTaggedBitcastsUntilGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SHARE_TAGGED_BITCASTS_UNTIL_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestShareTaggedBitcastsUntilGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerTestShareTaggedBitcastsUntilGCTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

rt::forward!(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_2> as Call: call(&self, asm: Ptr<TestInstance>) = Self::call);
rt::forward!(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_3> as Call: call(&self, asm: Ptr<TestInstance>) = Self::call);
rt::forward!(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_4> as Call: call(&self, asm: Ptr<TestInstance>) = Self::call);
rt::forward!(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_5> as Call: call(&self, asm: Ptr<TestInstance>) = Self::call);
rt::forward!(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_6> as Call: call(&self, asm: Ptr<TestInstance>) = Self::call);
rt::forward!(ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure<ReducerTestShareTaggedBitcastsUntilGCTestTestBodyClosure_7> as Call: call(&self, asm: Ptr<TestInstance>) = Self::call);

/// A GC at the end of a loop's body moves what an address from before the loop
/// points to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestDontShareTaggedBitcastsWithLoopTest {
    pub base: ReducerTest,
}

rt::derives!(ReducerTestDontShareTaggedBitcastsWithLoopTest, base: ReducerTest);

impl ReducerTestDontShareTaggedBitcastsWithLoopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure>(
                1,
                Ptr::to(&mut ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::TaggedBitcast)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kTaggedBitcast)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            327
        );
        test.run::<AssemblerValueNumberingReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>();
        expect_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::TaggedBitcast)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kTaggedBitcast)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc",
            329
        );
    }
}

pub static REDUCER_TEST_DONT_SHARE_TAGGED_BITCASTS_WITH_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_reducer_test_dont_share_tagged_bitcasts_with_loop_test_test_info() {
    *REDUCER_TEST_DONT_SHARE_TAGGED_BITCASTS_WITH_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DontShareTaggedBitcastsWithLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 308)).0), get_type_id_reducer_test(), SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 308), SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".p(), 308), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrReducerTestDontShareTaggedBitcastsWithLoopTest>(TestFactoryImpl::<ReducerTestDontShareTaggedBitcastsWithLoopTest>::new_reducer_test_dont_share_tagged_bitcasts_with_loop_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestDontShareTaggedBitcastsWithLoopTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let object = asm.get_parameter::<Object>(0);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(1).base,
            MemoryRepresentation::uint8(),
            0,
        );
        let loop_ = asm.call().new_loop_header();
        let exit = asm.call().new_block();
        let body = asm.call().new_block();
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(loop_);
        asm.call().bind(loop_);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).store_off_heap(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .bitcast_tagged_to_word_ptr(object)
                .base,
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(2).base,
            MemoryRepresentation::uint8(),
            0,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).branch_word32(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).is_smi(object),
            body,
            exit,
            BranchHint::None,
        );
        asm.call().bind(body);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).major_gc_for_compiler_testing();
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).goto(loop_);
        asm.call().bind(exit);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(object.base);
    }
}

impl ReducerTestDontShareTaggedBitcastsWithLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REDUCER_TEST_DONT_SHARE_TAGGED_BITCASTS_WITH_LOOP_TEST_VTABLE));
        // A GC at the end of a loop's body moves what an address from before the loop
        // points to.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestDontShareTaggedBitcastsWithLoopTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestDontShareTaggedBitcastsWithLoopTest),
    pub delete: unsafe fn(*mut ReducerTestDontShareTaggedBitcastsWithLoopTest),
    pub set_up: unsafe fn(*mut ReducerTestDontShareTaggedBitcastsWithLoopTest),
    pub tear_down: unsafe fn(*mut ReducerTestDontShareTaggedBitcastsWithLoopTest),
    pub test_body: unsafe fn(*mut ReducerTestDontShareTaggedBitcastsWithLoopTest),
    pub setup: unsafe fn(*mut ReducerTestDontShareTaggedBitcastsWithLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_DONT_SHARE_TAGGED_BITCASTS_WITH_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestDontShareTaggedBitcastsWithLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerTestDontShareTaggedBitcastsWithLoopTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
