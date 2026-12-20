// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/codegen-unittest.cc

use crate::copies::src::base::overflowing_math::NegateWithWraparound_i32;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_121d, unique_ptr_2e07, unique_ptr_2e1d, unique_ptr_4c62, unique_ptr_5961,
    unique_ptr_6f6a, unique_ptr_7171, unique_ptr_7501, unique_ptr_9442, unique_ptr_94c7, unique_ptr_9a68,
    unique_ptr_9cbe, unique_ptr_a56c, unique_ptr_f1d4, unique_ptr_f947,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_a67a9};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::copies::base::overflowing_math::{AddWithWraparound_isize, ShlWithWraparound_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;
use crate::test_::common::c_signature::{MachineTypeForC_f64, MachineTypeForC_isize};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::{FloatCompareWrapper, ValueHelper};
use crate::test_::unittests::compiler::codegen_tester::{
    BinopTester, BufferedRawMachineAssemblerTester, BufferedRawMachineAssemblerTester_void, CompareWrapper,
    Float64BinopTester, Int32BinopTester, RawMachineAssemblerTester_Tagged_Object, RawMachineAssemblerTester_i32,
    RawMachineAssemblerTester_void_ptr,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_b471, CmpEQImpl_e87b};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CodeGenTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest),
    pub delete: unsafe fn(*mut CodeGenTest),
    pub SetUp: unsafe fn(*mut CodeGenTest),
    pub TearDown: unsafe fn(*mut CodeGenTest),
    pub TestBody: unsafe fn(*mut CodeGenTest),
    pub Setup: unsafe fn(*mut CodeGenTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_VTABLE: rt::Const<(rt::VTable<CodeGenTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTest_vtable {
        destroy: CodeGenTest::dtor,
        delete: |p0| unsafe {
            CodeGenTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGenTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const CodeGenTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn RunNumberConstant(this: *mut Self, v: f64) {
        rt::local!(m, RawMachineAssemblerTester_Tagged_Object);
        RawMachineAssemblerTester_Tagged_Object::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        // TODO(dcarney): on x64 Smis are generated with the SmiConstantRegister
        let number =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
                Factory,
            >::NewNumber::<0>(
                Isolate::factory(RawMachineAssembler::isolate(&raw const (*m).base_RawMachineAssembler))
                    as *mut FactoryBase<Factory>,
                v,
            ));
        if IsSmi_Tagged_Object(number.internal_op_deref_const_1a7e3()) {
            return;
        }
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::NumberConstant(&raw mut (*m).base_RawMachineAssembler, v),
        );
        let result = CallHelper::<Tagged_Object>::Call_45(m as *mut CallHelper<Tagged_Object>);
        RawMachineAssemblerTester_Tagged_Object::CheckNumber(m, v, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_CompareWrapper_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_CompareWrapper_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_CompareWrapper_Test),
    pub delete: unsafe fn(*mut CodeGenTest_CompareWrapper_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_CompareWrapper_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_CompareWrapper_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_CompareWrapper_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_CompareWrapper_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_CompareWrapper_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_CompareWrapper_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_CompareWrapper_Test_vtable {
            destroy: CodeGenTest_CompareWrapper_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_CompareWrapper_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_CompareWrapper_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_CompareWrapper_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_CompareWrapper_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Who tests the testers?
        // If CompareWrapper is broken, then test expectations will be broken.
        let wWord32Equal = CompareWrapper::new(IrOpcode::kWord32Equal);
        let wInt32LessThan = CompareWrapper::new(IrOpcode::kInt32LessThan);
        let wInt32LessThanOrEqual = CompareWrapper::new(IrOpcode::kInt32LessThanOrEqual);
        let wUint32LessThan = CompareWrapper::new(IrOpcode::kUint32LessThan);
        let wUint32LessThanOrEqual = CompareWrapper::new(IrOpcode::kUint32LessThanOrEqual);
        let range_1 = ValueHelper::int32_vector();
        for a in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                let _cmp = CmpEQImpl_bool_bool(a == b, wWord32Equal.Int32Compare(a, b));
                rt::check!(_cmp, V8_Fatal, c"a == b == wWord32Equal.Int32Compare(a, b)");
                let _cmp = CmpEQImpl_bool_bool(a < b, wInt32LessThan.Int32Compare(a, b));
                rt::check!(_cmp, V8_Fatal, c"a < b == wInt32LessThan.Int32Compare(a, b)");
                let _cmp = CmpEQImpl_bool_bool(a <= b, wInt32LessThanOrEqual.Int32Compare(a, b));
                rt::check!(_cmp, V8_Fatal, c"a <= b == wInt32LessThanOrEqual.Int32Compare(a, b)");
            }
        }
        let range_3 = ValueHelper::uint32_vector();
        for a in rt::values(range_3.begin(), range_3.end()) {
            let range_4 = ValueHelper::uint32_vector();
            for b in rt::values(range_4.begin(), range_4.end()) {
                let _cmp = CmpEQImpl_bool_bool(a == b, wWord32Equal.Int32Compare(a as i32, b as i32));
                rt::check!(_cmp, V8_Fatal, c"a == b == wWord32Equal.Int32Compare(a, b)");
                let _cmp = CmpEQImpl_bool_bool(a < b, wUint32LessThan.Int32Compare(a as i32, b as i32));
                rt::check!(_cmp, V8_Fatal, c"a < b == wUint32LessThan.Int32Compare(a, b)");
                let _cmp = CmpEQImpl_bool_bool(a <= b, wUint32LessThanOrEqual.Int32Compare(a as i32, b as i32));
                rt::check!(_cmp, V8_Fatal, c"a <= b == wUint32LessThanOrEqual.Int32Compare(a, b)");
            }
        }
        let _cmp = CmpEQImpl_bool_bool(true, wWord32Equal.Int32Compare(0, 0));
        rt::check!(_cmp, V8_Fatal, c"true == wWord32Equal.Int32Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(true, wWord32Equal.Int32Compare(257, 257));
        rt::check!(_cmp, V8_Fatal, c"true == wWord32Equal.Int32Compare(257, 257)");
        let _cmp = CmpEQImpl_bool_bool(true, wWord32Equal.Int32Compare(65539, 65539));
        rt::check!(_cmp, V8_Fatal, c"true == wWord32Equal.Int32Compare(65539, 65539)");
        let _cmp = CmpEQImpl_bool_bool(true, wWord32Equal.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wWord32Equal.Int32Compare(-1, -1)");
        let _cmp = CmpEQImpl_bool_bool(true, wWord32Equal.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wWord32Equal.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(false, wWord32Equal.Int32Compare(0, 1));
        rt::check!(_cmp, V8_Fatal, c"false == wWord32Equal.Int32Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(false, wWord32Equal.Int32Compare(257, 256));
        rt::check!(_cmp, V8_Fatal, c"false == wWord32Equal.Int32Compare(257, 256)");
        let _cmp = CmpEQImpl_bool_bool(false, wWord32Equal.Int32Compare(65539, 65537));
        rt::check!(_cmp, V8_Fatal, c"false == wWord32Equal.Int32Compare(65539, 65537)");
        let _cmp = CmpEQImpl_bool_bool(false, wWord32Equal.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wWord32Equal.Int32Compare(-1, -2)");
        let _cmp = CmpEQImpl_bool_bool(false, wWord32Equal.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wWord32Equal.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(0, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(357, 357));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(357, 357)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(75539, 75539));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(75539, 75539)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(-1, -1)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThan.Int32Compare(0, 1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThan.Int32Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThan.Int32Compare(456, 457));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThan.Int32Compare(456, 457)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThan.Int32Compare(85537, 85539));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThan.Int32Compare(85537, 85539)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThan.Int32Compare(-2, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThan.Int32Compare(-2, -1)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThan.Int32Compare(-2, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThan.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(1, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(1, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(457, 456));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(457, 456)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(85539, 85537));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(85539, 85537)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(-1, -2)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThan.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(0, 0));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(357, 357));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(357, 357)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(75539, 75539));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(75539, 75539)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(-1, -1)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(0, 1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(456, 457));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(456, 457)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(85537, 85539));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(85537, 85539)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(-2, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(-2, -1)");
        let _cmp = CmpEQImpl_bool_bool(true, wInt32LessThanOrEqual.Int32Compare(-2, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThanOrEqual.Int32Compare(1, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThanOrEqual.Int32Compare(1, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThanOrEqual.Int32Compare(457, 456));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThanOrEqual.Int32Compare(457, 456)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThanOrEqual.Int32Compare(85539, 85537));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThanOrEqual.Int32Compare(85539, 85537)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThanOrEqual.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThanOrEqual.Int32Compare(-1, -2)");
        let _cmp = CmpEQImpl_bool_bool(false, wInt32LessThanOrEqual.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)");
        // Unsigned comparisons.
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(0, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(357, 357));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(357, 357)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(75539, 75539));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(75539, 75539)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(-1, -1)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(-1, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(-2999, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(-2999, 0)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(0, 1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(456, 457));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(456, 457)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(85537, 85539));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(85537, 85539)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(-11, -10));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(-11, -10)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(-2, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(0, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(0, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThan.Int32Compare(0, -2996));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThan.Int32Compare(0, -2996)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(1, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(1, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(457, 456));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(457, 456)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(85539, 85537));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(85539, 85537)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(-10, -21));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(-10, -21)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThan.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(0, 0));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(357, 357));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(357, 357)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(75539, 75539));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(75539, 75539)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(-1, -1)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(-1, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(0, 1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(456, 457));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(456, 457)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(85537, 85539));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(85537, 85539)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(-300, -299));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(-300, -299)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(-300, -300));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(-300, -300)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(-2, -1));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)");
        let _cmp = CmpEQImpl_bool_bool(true, wUint32LessThanOrEqual.Int32Compare(0, -2995));
        rt::check!(_cmp, V8_Fatal, c"true == wUint32LessThanOrEqual.Int32Compare(0, -2995)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThanOrEqual.Int32Compare(1, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThanOrEqual.Int32Compare(1, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThanOrEqual.Int32Compare(457, 456));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThanOrEqual.Int32Compare(457, 456)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThanOrEqual.Int32Compare(85539, 85537));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThanOrEqual.Int32Compare(85539, 85537)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThanOrEqual.Int32Compare(-130, -170));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThanOrEqual.Int32Compare(-130, -170)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThanOrEqual.Int32Compare(-1, -2));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)");
        let _cmp = CmpEQImpl_bool_bool(false, wUint32LessThanOrEqual.Int32Compare(-2997, 0));
        rt::check!(_cmp, V8_Fatal, c"false == wUint32LessThanOrEqual.Int32Compare(-2997, 0)");
        let wFloat64Equal = CompareWrapper::new(IrOpcode::kFloat64Equal);
        let wFloat64LessThan = CompareWrapper::new(IrOpcode::kFloat64LessThan);
        let wFloat64LessThanOrEqual = CompareWrapper::new(IrOpcode::kFloat64LessThanOrEqual);
        // Check NaN handling.
        let nan: f64 = f64::NAN;
        let inf: f64 = f64::INFINITY;
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(nan, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(nan, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(nan, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(nan, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(nan, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(nan, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(nan, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(nan, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(nan, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(nan, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(0.0, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(0.0, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(1.0, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(1.0, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(inf, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(inf, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(-inf, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(-inf, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(nan, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(nan, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(nan, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(nan, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(nan, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(nan, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(nan, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(nan, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(nan, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(nan, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(nan, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(nan, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(0.0, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(0.0, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(1.0, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(1.0, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(-inf, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(-inf, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(nan, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(nan, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(nan, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(nan, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(nan, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(nan, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(nan, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(nan, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(nan, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(nan, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(nan, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(nan, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(0.0, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(0.0, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(1.0, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(1.0, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(inf, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(inf, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(-inf, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(-inf, nan)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(nan, nan));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(nan, nan)");
        // Check inf handling.
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(inf, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(inf, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(inf, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(inf, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(0.0, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(0.0, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(1.0, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(1.0, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(-inf, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(-inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(0.0, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(0.0, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(1.0, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(1.0, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(-inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(-inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(inf, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(inf, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(inf, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(inf, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(0.0, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(0.0, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(1.0, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(1.0, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, inf)");
        // Check -inf handling.
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(-inf, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(-inf, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(-inf, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(-inf, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(-inf, inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(-inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(-inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(-inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(0.0, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(0.0, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(1.0, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(1.0, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(-inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(-inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(-inf, 0.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(-inf, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(-inf, 1.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(-inf, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(-inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(-inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(-inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(-inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(0.0, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(0.0, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(1.0, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(1.0, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(-inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(-inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-inf, 0.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, 0.0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-inf, 1.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, 1.0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-inf, inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(0.0, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(0.0, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(1.0, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(1.0, -inf)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(inf, -inf)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-inf, -inf));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, -inf)");
        // Check basic values.
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(0.0, 0.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(257.1, 257.1));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(257.1, 257.1)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(65539.1, 65539.1));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(65539.1, 65539.1)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64Equal.Float64Compare(-1.1, -1.1));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64Equal.Float64Compare(-1.1, -1.1)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(0.0, 1.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(257.2, 256.2));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(257.2, 256.2)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(65539.2, 65537.2));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(65539.2, 65537.2)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64Equal.Float64Compare(-1.2, -2.2));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64Equal.Float64Compare(-1.2, -2.2)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(0.0, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(357.3, 357.3));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(357.3, 357.3)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(75539.3, 75539.3));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(75539.3, 75539.3)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(-1.3, -1.3));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(-1.3, -1.3)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(0.0, 1.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(456.4, 457.4));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(456.4, 457.4)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(85537.4, 85539.4));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(85537.4, 85539.4)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThan.Float64Compare(-2.4, -1.4));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThan.Float64Compare(-2.4, -1.4)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(1.0, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(1, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(457.5, 456.5));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(457.5, 456.5)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(85539.5, 85537.5));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(85539.5, 85537.5)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThan.Float64Compare(-1.5, -2.5));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThan.Float64Compare(-1.5, -2.5)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(0.0, 0.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(0, 0)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(357.6, 357.6));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(357.6, 357.6)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(75539.6, 75539.6));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(75539.6, 75539.6)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-1.6, -1.6));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-1.6, -1.6)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(0.0, 1.0));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(0, 1)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(456.7, 457.7));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(456.7, 457.7)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(85537.7, 85539.7));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(85537.7, 85539.7)");
        let _cmp = CmpEQImpl_bool_bool(true, wFloat64LessThanOrEqual.Float64Compare(-2.7, -1.7));
        rt::check!(_cmp, V8_Fatal, c"true == wFloat64LessThanOrEqual.Float64Compare(-2.7, -1.7)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(1.0, 0.0));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(1, 0)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(457.8, 456.8));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(457.8, 456.8)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(85539.8, 85537.8));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(85539.8, 85537.8)");
        let _cmp = CmpEQImpl_bool_bool(false, wFloat64LessThanOrEqual.Float64Compare(-1.8, -2.8));
        rt::check!(_cmp, V8_Fatal, c"false == wFloat64LessThanOrEqual.Float64Compare(-1.8, -2.8)");
    }
}

pub static CodeGenTest_CompareWrapper_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_CompareWrapper_Test_test_info_() {
    *CodeGenTest_CompareWrapper_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5961);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareWrapper".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_5961::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_CompareWrapper_Test>>(TestFactoryImpl::<
                    CodeGenTest_CompareWrapper_Test,
                >::internal_new_bc12e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_CompareWrapper_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_ParametersEqual_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_ParametersEqual_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_ParametersEqual_Test),
    pub delete: unsafe fn(*mut CodeGenTest_ParametersEqual_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_ParametersEqual_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_ParametersEqual_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_ParametersEqual_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_ParametersEqual_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_ParametersEqual_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_ParametersEqual_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_ParametersEqual_Test_vtable {
            destroy: CodeGenTest_ParametersEqual_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_ParametersEqual_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_ParametersEqual_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_ParametersEqual_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_ParametersEqual_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        rt::check!(!p1.is_null(), V8_Fatal, c"p1");
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        rt::check!(!p0.is_null(), V8_Fatal, c"p0");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(
            p0,
            RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        rt::check!(_cmp, V8_Fatal, c"p0 == m.Parameter(0)");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Node>(
            p1,
            RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
        );
        rt::check!(_cmp, V8_Fatal, c"p1 == m.Parameter(1)");
    }
}

pub static CodeGenTest_ParametersEqual_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_ParametersEqual_Test_test_info_() {
    *CodeGenTest_ParametersEqual_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9cbe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParametersEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    308,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                308,
            ),
            unique_ptr_9cbe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_ParametersEqual_Test>>(TestFactoryImpl::<
                    CodeGenTest_ParametersEqual_Test,
                >::internal_new_6a8af(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_ParametersEqual_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunEmpty_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunEmpty_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunEmpty_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunEmpty_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunEmpty_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunEmpty_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunEmpty_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunEmpty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunEmpty_Test_vtable {
            destroy: CodeGenTest_RunEmpty_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunEmpty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunEmpty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = &raw const CodeGenTest_RunEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(0, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
        rt::check!(_cmp, V8_Fatal, c"0 == m.Call()");
    }
}

pub static CodeGenTest_RunEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunEmpty_Test_test_info_() {
    *CodeGenTest_RunEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e07);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_2e07::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunEmpty_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunEmpty_Test,
                >::internal_new_8195e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunInt32Constants_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunInt32Constants_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunInt32Constants_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunInt32Constants_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunInt32Constants_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunInt32Constants_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunInt32Constants_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunInt32Constants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunInt32Constants_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGenTest_RunInt32Constants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTest_RunInt32Constants_Test_vtable {
        destroy: CodeGenTest_RunInt32Constants_Test::dtor,
        delete: |p0| unsafe {
            CodeGenTest_RunInt32Constants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGenTest_RunInt32Constants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGenTest_RunInt32Constants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunInt32Constants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m = rt::guard(m);
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base_RawMachineAssembler, i),
            );
            let _cmp =
                base_CmpEQImpl_T_T_424_52daf(i, CallHelper::<i32>::compiler_Call_27_e7059(m as *mut CallHelper<i32>));
            rt::check!(_cmp, V8_Fatal, c"i == m.Call()");
        }
    }
}

pub static CodeGenTest_RunInt32Constants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunInt32Constants_Test_test_info_() {
    *CodeGenTest_RunInt32Constants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a68);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunInt32Constants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    325,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                325,
            ),
            unique_ptr_9a68::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunInt32Constants_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunInt32Constants_Test,
                >::internal_new_da78f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunInt32Constants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunSmiConstants_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunSmiConstants_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunSmiConstants_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunSmiConstants_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunSmiConstants_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunSmiConstants_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunSmiConstants_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunSmiConstants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunSmiConstants_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunSmiConstants_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunSmiConstants_Test_vtable {
            destroy: CodeGenTest_RunSmiConstants_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunSmiConstants_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunSmiConstants_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunSmiConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunSmiConstants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {}
    }
}

pub static CodeGenTest_RunSmiConstants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunSmiConstants_Test_test_info_() {
    *CodeGenTest_RunSmiConstants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f6a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunSmiConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_6f6a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunSmiConstants_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunSmiConstants_Test,
                >::internal_new_44384(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunSmiConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunNumberConstants_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunNumberConstants_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunNumberConstants_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunNumberConstants_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunNumberConstants_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunNumberConstants_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunNumberConstants_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunNumberConstants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunNumberConstants_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGenTest_RunNumberConstants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTest_RunNumberConstants_Test_vtable {
        destroy: CodeGenTest_RunNumberConstants_Test::dtor,
        delete: |p0| unsafe {
            CodeGenTest_RunNumberConstants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGenTest_RunNumberConstants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGenTest_RunNumberConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunNumberConstants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let range_1 = ValueHelper::float64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, i as f64);
        }
        let mut i: i32 = 1;
        while i < Smi::kMaxValue && i != 0 {
            CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, i as f64);
            CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, NegateWithWraparound_i32(i) as f64);
            CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, (i | 1) as f64);
            CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, (i | 3) as f64);
            i = ShlWithWraparound_i32(i, 1);
        }
        CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, Smi::kMaxValue as f64);
        CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, (Smi::kMaxValue - 1) as f64);
        CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, Smi::kMinValue as f64);
        CodeGenTest::RunNumberConstant(this as *mut CodeGenTest, (Smi::kMinValue + 1) as f64);
    }
}

pub static CodeGenTest_RunNumberConstants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunNumberConstants_Test_test_info_() {
    *CodeGenTest_RunNumberConstants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_94c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunNumberConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_94c7::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunNumberConstants_Test>>(TestFactoryImpl::<
                        CodeGenTest_RunNumberConstants_Test,
                    >::internal_new_a6edd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunNumberConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunEmptyString_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunEmptyString_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunEmptyString_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunEmptyString_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunEmptyString_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunEmptyString_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunEmptyString_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunEmptyString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunEmptyString_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunEmptyString_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunEmptyString_Test_vtable {
            destroy: CodeGenTest_RunEmptyString_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunEmptyString_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunEmptyString_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunEmptyString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunEmptyString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_Tagged_Object);
        RawMachineAssemblerTester_Tagged_Object::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::StringConstant(&raw mut (*m).base_RawMachineAssembler, c"empty".as_ptr()),
        );
        RawMachineAssemblerTester_Tagged_Object::CheckString(
            m,
            c"empty".as_ptr(),
            CallHelper::<Tagged_Object>::Call_45(m as *mut CallHelper<Tagged_Object>),
        );
    }
}

pub static CodeGenTest_RunEmptyString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunEmptyString_Test_test_info_() {
    *CodeGenTest_RunEmptyString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunEmptyString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    368,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                368,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                368,
            ),
            unique_ptr_4c62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunEmptyString_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunEmptyString_Test,
                >::internal_new_40174(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunEmptyString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunHeapConstant_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunHeapConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunHeapConstant_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunHeapConstant_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunHeapConstant_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunHeapConstant_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunHeapConstant_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunHeapConstant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunHeapConstant_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunHeapConstant_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunHeapConstant_Test_vtable {
            destroy: CodeGenTest_RunHeapConstant_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunHeapConstant_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunHeapConstant_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunHeapConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunHeapConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_Tagged_Object);
        RawMachineAssemblerTester_Tagged_Object::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::StringConstant(&raw mut (*m).base_RawMachineAssembler, c"empty".as_ptr()),
        );
        RawMachineAssemblerTester_Tagged_Object::CheckString(
            m,
            c"empty".as_ptr(),
            CallHelper::<Tagged_Object>::Call_45(m as *mut CallHelper<Tagged_Object>),
        );
    }
}

pub static CodeGenTest_RunHeapConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunHeapConstant_Test_test_info_() {
    *CodeGenTest_RunHeapConstant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7501);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunHeapConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    374,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                374,
            ),
            unique_ptr_7501::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunHeapConstant_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunHeapConstant_Test,
                >::internal_new_39f9a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunHeapConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunHeapNumberConstant_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunHeapNumberConstant_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunHeapNumberConstant_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunHeapNumberConstant_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunHeapNumberConstant_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunHeapNumberConstant_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunHeapNumberConstant_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunHeapNumberConstant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunHeapNumberConstant_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGenTest_RunHeapNumberConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTest_RunHeapNumberConstant_Test_vtable {
        destroy: CodeGenTest_RunHeapNumberConstant_Test::dtor,
        delete: |p0| unsafe {
            CodeGenTest_RunHeapNumberConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGenTest_RunHeapNumberConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGenTest_RunHeapNumberConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunHeapNumberConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_void_ptr);
        RawMachineAssemblerTester_void_ptr::ctor(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _m = rt::guard(m);
        let number = Handle::<HeapObject>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
            Isolate::factory(RawMachineAssembler::isolate(&raw const (*m).base_RawMachineAssembler))
                as *mut FactoryBase<Factory>,
            100.5,
        ));
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::HeapConstant(&raw mut (*m).base_RawMachineAssembler, number),
        );
        let result = Cast_HeapObject_Object_Tagged(
            Tagged_Object::new_usize(CallHelper::<*mut rt::c_void>::compiler_Call_27_08f07(
                m as *mut CallHelper<*mut rt::c_void>,
            ) as usize),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = CmpEQImpl_b471(result, number.internal_op_deref_const_34859());
        rt::check!(_cmp, V8_Fatal, c"result == *number");
    }
}

pub static CodeGenTest_RunHeapNumberConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunHeapNumberConstant_Test_test_info_() {
    *CodeGenTest_RunHeapNumberConstant_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9442);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RunHeapNumberConstant".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        380,
                    );
                    t_2.live()
                },
                GetTypeId_CodeGenTest(),
                SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    380,
                ),
                SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    380,
                ),
                unique_ptr_9442::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunHeapNumberConstant_Test>>(
                        TestFactoryImpl::<CodeGenTest_RunHeapNumberConstant_Test>::internal_new_a1445(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CodeGenTest_RunHeapNumberConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam1_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam1_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunParam1_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunParam1_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunParam1_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunParam1_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunParam1_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunParam1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunParam1_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunParam1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunParam1_Test_vtable {
            destroy: CodeGenTest_RunParam1_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunParam1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunParam1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunParam1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = &raw const CodeGenTest_RunParam1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        RawMachineAssembler::Return(
            &raw mut (*m).base_RawMachineAssembler,
            RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
        );
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let result = CallHelper::<i32>::Call_i32(m as *mut CallHelper<i32>, i);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(i, result);
            rt::check!(_cmp, V8_Fatal, c"i == result");
        }
    }
}

pub static CodeGenTest_RunParam1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunParam1_Test_test_info_() {
    *CodeGenTest_RunParam1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_121d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunParam1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_121d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunParam1_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunParam1_Test,
                >::internal_new_2c6ec(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunParam1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam2_1_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam2_1_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunParam2_1_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunParam2_1_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunParam2_1_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunParam2_1_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunParam2_1_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunParam2_1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunParam2_1_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunParam2_1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunParam2_1_Test_vtable {
            destroy: CodeGenTest_RunParam2_1_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunParam2_1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunParam2_1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunParam2_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = &raw const CodeGenTest_RunParam2_1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        let p0 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, p0);
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let result = CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, i, -9999);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(i, result);
            rt::check!(_cmp, V8_Fatal, c"i == result");
        }
    }
}

pub static CodeGenTest_RunParam2_1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunParam2_1_Test_test_info_() {
    *CodeGenTest_RunParam2_1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a56c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunParam2_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                400,
            ),
            unique_ptr_a56c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunParam2_1_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunParam2_1_Test,
                >::internal_new_e2163(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunParam2_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam2_2_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam2_2_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunParam2_2_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunParam2_2_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunParam2_2_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunParam2_2_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunParam2_2_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunParam2_2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunParam2_2_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunParam2_2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunParam2_2_Test_vtable {
            destroy: CodeGenTest_RunParam2_2_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunParam2_2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunParam2_2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunParam2_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = &raw const CodeGenTest_RunParam2_2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, RawMachineAssemblerTester_i32);
        RawMachineAssemblerTester_i32::ctor_MachineType_MachineType(
            m,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            MachineType::Int32(),
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0);
        let p1 = RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1);
        RawMachineAssembler::Return(&raw mut (*m).base_RawMachineAssembler, p1);
        let range_1 = ValueHelper::int32_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let result = CallHelper::<i32>::Call_i32_i32(m as *mut CallHelper<i32>, -7777, i);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(i, result);
            rt::check!(_cmp, V8_Fatal, c"i == result");
        }
    }
}

pub static CodeGenTest_RunParam2_2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunParam2_2_Test_test_info_() {
    *CodeGenTest_RunParam2_2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7171);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunParam2_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                414,
            ),
            unique_ptr_7171::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunParam2_2_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunParam2_2_Test,
                >::internal_new_84cd9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunParam2_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam3_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunParam3_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunParam3_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunParam3_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunParam3_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunParam3_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunParam3_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunParam3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunParam3_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunParam3_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunParam3_Test_vtable {
            destroy: CodeGenTest_RunParam3_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunParam3_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunParam3_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunParam3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = &raw const CodeGenTest_RunParam3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for i in 0..3i32 {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor_MachineType_cf37(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int32(),
                MachineType::Int32(),
                MachineType::Int32(),
            );
            let _m = rt::guard(m);
            let mut nodes: [*mut Node; 3] = [
                RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 0),
                RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 1),
                RawMachineAssembler::Parameter(&raw mut (*m).base_RawMachineAssembler, 2),
            ];
            RawMachineAssembler::Return(
                &raw mut (*m).base_RawMachineAssembler,
                *(&raw mut nodes as *mut *mut Node).offset(i as isize),
            );
            let mut p: [i32; 3] = [-99, -77, -88];
            let range_1 = ValueHelper::int32_vector();
            for j in rt::values(range_1.begin(), range_1.end()) {
                *(&raw mut p as *mut i32).offset(i as isize) = j;
                let result = CallHelper::<i32>::Call_i32_i32_i32(m as *mut CallHelper<i32>, p[0], p[1], p[2]);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(j, result);
                rt::check!(_cmp, V8_Fatal, c"j == result");
            }
        }
    }
}

pub static CodeGenTest_RunParam3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunParam3_Test_test_info_() {
    *CodeGenTest_RunParam3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f947);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunParam3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                428,
            ),
            unique_ptr_f947::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunParam3_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunParam3_Test,
                >::internal_new_ebc1d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunParam3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunBinopTester_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunBinopTester_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunBinopTester_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunBinopTester_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunBinopTester_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunBinopTester_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunBinopTester_Test),
    pub Setup: unsafe fn(*mut CodeGenTest_RunBinopTester_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunBinopTester_Test_VTABLE: rt::Const<(rt::VTable<CodeGenTest_RunBinopTester_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTest_RunBinopTester_Test_vtable {
            destroy: CodeGenTest_RunBinopTester_Test::dtor,
            delete: |p0| unsafe {
                CodeGenTest_RunBinopTester_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: CodeGenTest_RunBinopTester_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeGenTest_RunBinopTester_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunBinopTester_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m = rt::guard(m);
            rt::local!(bt, Int32BinopTester);
            Int32BinopTester::ctor(bt, m);
            BinopTester::<i32, false>::compiler_AddReturn_Node_ptr_84721(
                bt as *mut BinopTester<i32, false>,
                (*bt).base.param0,
            );
            let range_1 = ValueHelper::int32_vector();
            for i in rt::values(range_1.begin(), range_1.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    i,
                    BinopTester::<i32, false>::call_i32(bt as *mut BinopTester<i32, false>, i, 777),
                );
                rt::check!(_cmp, V8_Fatal, c"i == bt.call(i, 777)");
            }
        }
        {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m_2 = rt::guard(m);
            rt::local!(bt, Int32BinopTester);
            Int32BinopTester::ctor(bt, m);
            BinopTester::<i32, false>::compiler_AddReturn_Node_ptr_84721(
                bt as *mut BinopTester<i32, false>,
                (*bt).base.param1,
            );
            let range_2 = ValueHelper::int32_vector();
            for i in rt::values(range_2.begin(), range_2.end()) {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    i,
                    BinopTester::<i32, false>::call_i32(bt as *mut BinopTester<i32, false>, 666, i),
                );
                rt::check!(_cmp, V8_Fatal, c"i == bt.call(666, i)");
            }
        }
        {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m_3 = rt::guard(m);
            rt::local!(bt, Float64BinopTester);
            Float64BinopTester::ctor(bt, m);
            BinopTester::<f64, true>::compiler_AddReturn_Node_ptr_76327(
                bt as *mut BinopTester<f64, true>,
                (*bt).base.param0,
            );
            let range_3 = ValueHelper::float64_vector();
            for i in rt::values(range_3.begin(), range_3.end()) {
                let _cmp = CmpEQImpl_e87b(
                    FloatCompareWrapper::<f64>::new(i),
                    FloatCompareWrapper::<f64>::new(BinopTester::<f64, true>::call(
                        bt as *mut BinopTester<f64, true>,
                        i,
                        9.0,
                    )),
                );
                rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(i) == DoubleWrapper(bt.call(i, 9.0))");
            }
        }
        {
            rt::local!(m, RawMachineAssemblerTester_i32);
            RawMachineAssemblerTester_i32::ctor(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m_4 = rt::guard(m);
            rt::local!(bt, Float64BinopTester);
            Float64BinopTester::ctor(bt, m);
            BinopTester::<f64, true>::compiler_AddReturn_Node_ptr_76327(
                bt as *mut BinopTester<f64, true>,
                (*bt).base.param1,
            );
            let range_4 = ValueHelper::float64_vector();
            for i in rt::values(range_4.begin(), range_4.end()) {
                let _cmp = CmpEQImpl_e87b(
                    FloatCompareWrapper::<f64>::new(i),
                    FloatCompareWrapper::<f64>::new(BinopTester::<f64, true>::call(
                        bt as *mut BinopTester<f64, true>,
                        -11.25,
                        i,
                    )),
                );
                rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(i) == DoubleWrapper(bt.call(-11.25, i))");
            }
        }
    }
}

pub static CodeGenTest_RunBinopTester_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunBinopTester_Test_test_info_() {
    *CodeGenTest_RunBinopTester_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e1d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunBinopTester".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    445,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                445,
            ),
            unique_ptr_2e1d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeGenTest_RunBinopTester_Test>>(TestFactoryImpl::<
                    CodeGenTest_RunBinopTester_Test,
                >::internal_new_fd0a2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunBinopTester_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}

// TODO(ahaas): run int64 tests on all platforms when supported.

pub unsafe fn Add4(a: isize, b: isize, c: isize, d: isize) -> isize {
    // Operate on uint64_t values to avoid undefined behavior.
    a.wrapping_add(b).wrapping_add(c).wrapping_add(d)
}

pub unsafe fn Add3(a: isize, b: isize, c: isize) -> isize { Add4(a, b, c, 0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test {
    pub base: CodeGenTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_vtable {
    pub destroy: unsafe fn(*mut CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test),
    pub delete: unsafe fn(*mut CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test),
    pub SetUp: unsafe fn(*mut CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test),
    pub TearDown: unsafe fn(*mut CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test),
    pub TestBody: unsafe fn(*mut CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test),
    pub Setup: unsafe fn(
        *mut CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_VTABLE: rt::Const<(
    rt::VTable<CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_vtable {
        destroy: CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test::dtor,
        delete: |p0| unsafe {
            CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeGenTest::ctor(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(m, BufferedRawMachineAssemblerTester<isize>);
            BufferedRawMachineAssemblerTester::<isize>::compiler_ctor_Isolate_ptr_Zone_ptr_106_bb630(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m = rt::guard(m);
            BufferedRawMachineAssemblerTester::<isize>::compiler_Return_Node_ptr_c3d1a(
                m,
                RawMachineAssembler::Int64Constant(&raw mut (*m).base.base_RawMachineAssembler, 0x12500000000),
            );
            let _cmp = CmpEQImpl_isize_isize(
                0x12500000000,
                BufferedRawMachineAssemblerTester::<isize>::compiler_Call_155_93894(m),
            );
            rt::check!(_cmp, V8_Fatal, c"0x12500000000 == m.Call()");
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester<f64>);
            BufferedRawMachineAssemblerTester::<f64>::compiler_ctor_MachineType_Isolate_ptr_Zone_ptr_MachineType_106_edc2a(m, TestWithIsolate::i_isolate(this as *const TestWithIsolate), WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>), MachineType::Float64());
            let _m_2 = rt::guard(m);
            BufferedRawMachineAssemblerTester::<f64>::compiler_Return_Node_ptr_06f15(
                m,
                BufferedRawMachineAssemblerTester::<f64>::Parameter(m, 0),
            );
            let range_1 = ValueHelper::float64_vector();
            for i in rt::values(range_1.begin(), range_1.end()) {
                let _cmp = CmpEQImpl_e87b(
                    FloatCompareWrapper::<f64>::new(i),
                    FloatCompareWrapper::<f64>::new(
                        BufferedRawMachineAssemblerTester::<f64>::compiler_Call_f64_f64_155_96ce5(m, i),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(i) == DoubleWrapper(m.Call(i))");
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester<isize>);
            BufferedRawMachineAssemblerTester::<isize>::compiler_ctor_MachineType_MachineType_Isolate_ptr_Zone_ptr_MachineType_MachineType_10_55c70(m, TestWithIsolate::i_isolate(this as *const TestWithIsolate), WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>), MachineType::Int64(), MachineType::Int64());
            let _m_3 = rt::guard(m);
            BufferedRawMachineAssemblerTester::<isize>::compiler_Return_Node_ptr_c3d1a(
                m,
                RawMachineAssembler::Int64Add(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 0),
                    BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 1),
                ),
            );
            let range_2 = ValueHelper::int64_vector();
            for i in rt::values(range_2.begin(), range_2.end()) {
                let range_3 = ValueHelper::int64_vector();
                for j in rt::values(range_3.begin(), range_3.end()) {
                    let _cmp = CmpEQImpl_isize_isize(
                        AddWithWraparound_isize(i, j),
                        BufferedRawMachineAssemblerTester::<isize>::compiler_Call_isize_isize_isize_isize_155_3e8c9(
                            m, i, j,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"base::AddWithWraparound(i, j) == m.Call(i, j)");
                    let _cmp = CmpEQImpl_isize_isize(
                        AddWithWraparound_isize(j, i),
                        BufferedRawMachineAssemblerTester::<isize>::compiler_Call_isize_isize_isize_isize_155_3e8c9(
                            m, j, i,
                        ),
                    );
                    rt::check!(_cmp, V8_Fatal, c"base::AddWithWraparound(j, i) == m.Call(j, i)");
                }
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester<isize>);
            BufferedRawMachineAssemblerTester::<isize>::ctor_MachineType_f7ca(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
            );
            let _m_4 = rt::guard(m);
            BufferedRawMachineAssemblerTester::<isize>::compiler_Return_Node_ptr_c3d1a(
                m,
                RawMachineAssembler::Int64Add(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::Int64Add(
                        &raw mut (*m).base.base_RawMachineAssembler,
                        BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 0),
                        BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 1),
                    ),
                    BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 2),
                ),
            );
            let range_4 = ValueHelper::int64_vector();
            for i in rt::values(range_4.begin(), range_4.end()) {
                let range_5 = ValueHelper::int64_vector();
                for j in rt::values(range_5.begin(), range_5.end()) {
                    let _cmp = CmpEQImpl_isize_isize(
                        Add3(i, i, j),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize(m, i, i, j),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add3(i, i, j) == m.Call(i, i, j)");
                    let _cmp = CmpEQImpl_isize_isize(
                        Add3(i, j, i),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize(m, i, j, i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add3(i, j, i) == m.Call(i, j, i)");
                    let _cmp = CmpEQImpl_isize_isize(
                        Add3(j, i, i),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize(m, j, i, i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add3(j, i, i) == m.Call(j, i, i)");
                }
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester<isize>);
            BufferedRawMachineAssemblerTester::<isize>::ctor_MachineType_a707(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
            );
            let _m_5 = rt::guard(m);
            BufferedRawMachineAssemblerTester::<isize>::compiler_Return_Node_ptr_c3d1a(
                m,
                RawMachineAssembler::Int64Add(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::Int64Add(
                        &raw mut (*m).base.base_RawMachineAssembler,
                        RawMachineAssembler::Int64Add(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 0),
                            BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 1),
                        ),
                        BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 2),
                    ),
                    BufferedRawMachineAssemblerTester::<isize>::Parameter(m, 3),
                ),
            );
            let range_6 = ValueHelper::int64_vector();
            for i in rt::values(range_6.begin(), range_6.end()) {
                let range_7 = ValueHelper::int64_vector();
                for j in rt::values(range_7.begin(), range_7.end()) {
                    let _cmp = CmpEQImpl_isize_isize(
                        Add4(i, i, i, j),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize_isize(m, i, i, i, j),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add4(i, i, i, j) == m.Call(i, i, i, j)");
                    let _cmp = CmpEQImpl_isize_isize(
                        Add4(i, i, j, i),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize_isize(m, i, i, j, i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add4(i, i, j, i) == m.Call(i, i, j, i)");
                    let _cmp = CmpEQImpl_isize_isize(
                        Add4(i, j, i, i),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize_isize(m, i, j, i, i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add4(i, j, i, i) == m.Call(i, j, i, i)");
                    let _cmp = CmpEQImpl_isize_isize(
                        Add4(j, i, i, i),
                        BufferedRawMachineAssemblerTester::<isize>::Call_isize_isize_isize_isize(m, j, i, i, i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Add4(j, i, i, i) == m.Call(j, i, i, i)");
                }
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester_void);
            BufferedRawMachineAssemblerTester_void::ctor(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
            );
            let _m_6 = rt::guard(m);
            let mut result: isize = 0;
            RawMachineAssembler::Store(
                &raw mut (*m).base.base_RawMachineAssembler,
                MachineTypeForC_isize().representation(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::Int64Constant(&raw mut (*m).base.base_RawMachineAssembler, 0x12500000000),
                kNoWriteBarrier,
            );
            RawMachineAssembler::Return(
                &raw mut (*m).base.base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 0),
            );
            BufferedRawMachineAssemblerTester_void::Call(m);
            let _cmp = CmpEQImpl_isize_isize(0x12500000000, result);
            rt::check!(_cmp, V8_Fatal, c"0x12500000000 == result");
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester_void);
            BufferedRawMachineAssemblerTester_void::ctor_MachineType(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Float64(),
            );
            let _m_7 = rt::guard(m);
            let mut result = 0.0f64;
            RawMachineAssembler::Store(
                &raw mut (*m).base.base_RawMachineAssembler,
                MachineTypeForC_f64().representation(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut result as *mut rt::c_void,
                ),
                BufferedRawMachineAssemblerTester_void::Parameter(m, 0),
                kNoWriteBarrier,
            );
            RawMachineAssembler::Return(
                &raw mut (*m).base.base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 0),
            );
            let range_8 = ValueHelper::float64_vector();
            for i in rt::values(range_8.begin(), range_8.end()) {
                BufferedRawMachineAssemblerTester_void::Call_f64(m, i);
                let _cmp = CmpEQImpl_e87b(FloatCompareWrapper::<f64>::new(i), FloatCompareWrapper::<f64>::new(result));
                rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(i) == DoubleWrapper(result)");
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester_void);
            BufferedRawMachineAssemblerTester_void::ctor_MachineType_MachineType(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int64(),
                MachineType::Int64(),
            );
            let _m_8 = rt::guard(m);
            let mut result: isize = 0;
            RawMachineAssembler::Store(
                &raw mut (*m).base.base_RawMachineAssembler,
                MachineTypeForC_isize().representation(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::Int64Add(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    BufferedRawMachineAssemblerTester_void::Parameter(m, 0),
                    BufferedRawMachineAssemblerTester_void::Parameter(m, 1),
                ),
                kNoWriteBarrier,
            );
            RawMachineAssembler::Return(
                &raw mut (*m).base.base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 0),
            );
            let range_9 = ValueHelper::int64_vector();
            for i in rt::values(range_9.begin(), range_9.end()) {
                let range_10 = ValueHelper::int64_vector();
                for j in rt::values(range_10.begin(), range_10.end()) {
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize(m, i, j);
                    let _cmp = CmpEQImpl_isize_isize(AddWithWraparound_isize(i, j), result);
                    rt::check!(_cmp, V8_Fatal, c"base::AddWithWraparound(i, j) == result");
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize(m, j, i);
                    let _cmp = CmpEQImpl_isize_isize(AddWithWraparound_isize(j, i), result);
                    rt::check!(_cmp, V8_Fatal, c"base::AddWithWraparound(j, i) == result");
                }
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester_void);
            BufferedRawMachineAssemblerTester_void::ctor_MachineType_79af(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
            );
            let _m_9 = rt::guard(m);
            let mut result: isize = 0;
            RawMachineAssembler::Store(
                &raw mut (*m).base.base_RawMachineAssembler,
                MachineTypeForC_isize().representation(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::Int64Add(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::Int64Add(
                        &raw mut (*m).base.base_RawMachineAssembler,
                        BufferedRawMachineAssemblerTester_void::Parameter(m, 0),
                        BufferedRawMachineAssemblerTester_void::Parameter(m, 1),
                    ),
                    BufferedRawMachineAssemblerTester_void::Parameter(m, 2),
                ),
                kNoWriteBarrier,
            );
            RawMachineAssembler::Return(
                &raw mut (*m).base.base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 0),
            );
            let range_11 = ValueHelper::int64_vector();
            for i in rt::values(range_11.begin(), range_11.end()) {
                let range_12 = ValueHelper::int64_vector();
                for j in rt::values(range_12.begin(), range_12.end()) {
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize(m, i, i, j);
                    let _cmp = CmpEQImpl_isize_isize(Add3(i, i, j), result);
                    rt::check!(_cmp, V8_Fatal, c"Add3(i, i, j) == result");
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize(m, i, j, i);
                    let _cmp = CmpEQImpl_isize_isize(Add3(i, j, i), result);
                    rt::check!(_cmp, V8_Fatal, c"Add3(i, j, i) == result");
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize(m, j, i, i);
                    let _cmp = CmpEQImpl_isize_isize(Add3(j, i, i), result);
                    rt::check!(_cmp, V8_Fatal, c"Add3(j, i, i) == result");
                }
            }
        }
        {
            rt::local!(m, BufferedRawMachineAssemblerTester_void);
            BufferedRawMachineAssemblerTester_void::ctor_MachineType_009f(
                m,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
            );
            let _m_10 = rt::guard(m);
            let mut result: isize = 0;
            RawMachineAssembler::Store(
                &raw mut (*m).base.base_RawMachineAssembler,
                MachineTypeForC_isize().representation(),
                RawMachineAssembler::PointerConstant(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::Int64Add(
                    &raw mut (*m).base.base_RawMachineAssembler,
                    RawMachineAssembler::Int64Add(
                        &raw mut (*m).base.base_RawMachineAssembler,
                        RawMachineAssembler::Int64Add(
                            &raw mut (*m).base.base_RawMachineAssembler,
                            BufferedRawMachineAssemblerTester_void::Parameter(m, 0),
                            BufferedRawMachineAssemblerTester_void::Parameter(m, 1),
                        ),
                        BufferedRawMachineAssemblerTester_void::Parameter(m, 2),
                    ),
                    BufferedRawMachineAssemblerTester_void::Parameter(m, 3),
                ),
                kNoWriteBarrier,
            );
            RawMachineAssembler::Return(
                &raw mut (*m).base.base_RawMachineAssembler,
                RawMachineAssembler::Int32Constant(&raw mut (*m).base.base_RawMachineAssembler, 0),
            );
            let range_13 = ValueHelper::int64_vector();
            for i in rt::values(range_13.begin(), range_13.end()) {
                let range_14 = ValueHelper::int64_vector();
                for j in rt::values(range_14.begin(), range_14.end()) {
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize_isize(m, i, i, i, j);
                    let _cmp = CmpEQImpl_isize_isize(Add4(i, i, i, j), result);
                    rt::check!(_cmp, V8_Fatal, c"Add4(i, i, i, j) == result");
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize_isize(m, i, i, j, i);
                    let _cmp = CmpEQImpl_isize_isize(Add4(i, i, j, i), result);
                    rt::check!(_cmp, V8_Fatal, c"Add4(i, i, j, i) == result");
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize_isize(m, i, j, i, i);
                    let _cmp = CmpEQImpl_isize_isize(Add4(i, j, i, i), result);
                    rt::check!(_cmp, V8_Fatal, c"Add4(i, j, i, i) == result");
                    BufferedRawMachineAssemblerTester_void::Call_isize_isize_isize_isize(m, j, i, i, i);
                    let _cmp = CmpEQImpl_isize_isize(Add4(j, i, i, i), result);
                    rt::check!(_cmp, V8_Fatal, c"Add4(j, i, i, i) == result");
                }
            }
        }
    }
}

pub static CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_test_info_() {
    *CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunBufferedRawMachineAssemblerTesterTester".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            GetTypeId_CodeGenTest(),
            SuiteApiResolver::<CodeGenTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver::<CodeGenTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                495,
            ),
            unique_ptr_f1d4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test>,
                >(TestFactoryImpl::<
                    CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test,
                >::internal_new_69178());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTest_RunBufferedRawMachineAssemblerTesterTester_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeGenTest::dtor(this as *mut CodeGenTest); }
}
