// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/codegen-unittest.cc

use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::lib::memory::{
    UniquePtrCodeGenTestCompareWrapperTest, UniquePtrCodeGenTestParametersEqualTest,
    UniquePtrCodeGenTestRunBinopTesterTest, UniquePtrCodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest,
    UniquePtrCodeGenTestRunEmptyStringTest, UniquePtrCodeGenTestRunEmptyTest, UniquePtrCodeGenTestRunHeapConstantTest,
    UniquePtrCodeGenTestRunHeapNumberConstantTest, UniquePtrCodeGenTestRunInt32ConstantsTest,
    UniquePtrCodeGenTestRunNumberConstantsTest, UniquePtrCodeGenTestRunParam1Test, UniquePtrCodeGenTestRunParam2_1Test,
    UniquePtrCodeGenTestRunParam2_2Test, UniquePtrCodeGenTestRunParam3Test, UniquePtrCodeGenTestRunSmiConstantsTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check_2, check_eq, check_eq_4, cmp_eq_impl_ptr, v8_fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_eq_impl_isize;
use crate::src::copies::base::overflowing_math::{add_with_wraparound_isize, shl_with_wraparound_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::test_::common::c_signature::{machine_type_for_c_f64, machine_type_for_c_isize};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq};
use crate::test_::unittests::compiler::codegen_tester::{
    BinopTester, BufferedRawMachineAssemblerTester, BufferedRawMachineAssemblerTesterVoid, CompareWrapper,
    Float64BinopTester, Int32BinopTester, RawMachineAssemblerTester,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_heap_object_heap_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_code_gen_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest {
    pub base: TestWithIsolateAndZone,
}

impl CodeGenTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn run_number_constant(this: *mut Self, v: f64) {
        rt::object!(
            m = RawMachineAssemblerTester::<TaggedObject>::construct_object(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        // TODO(dcarney): on x64 Smis are generated with the SmiConstantRegister
        let number = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(RawMachineAssembler::isolate(rt::base_after::<CallHelper<TaggedObject>, _, _>(m)))
                as *mut FactoryBase<Factory>,
            v,
        ));
        if is_smi_object(number.deref_object()) {
            return;
        }
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<TaggedObject>, _, _>(m),
            RawMachineAssembler::number_constant(rt::base_after::<CallHelper<TaggedObject>, _, _>(m), v),
        );
        let result = CallHelper::<TaggedObject>::call_object(m as *mut CallHelper<TaggedObject>);
        RawMachineAssemblerTester::<TaggedObject>::check_number(m, v, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTest),
    pub delete: unsafe fn(*mut CodeGenTest),
    pub set_up: unsafe fn(*mut CodeGenTest),
    pub tear_down: unsafe fn(*mut CodeGenTest),
    pub test_body: unsafe fn(*mut CodeGenTest),
    pub setup: unsafe fn(*mut CodeGenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTestVtable {
        destroy: CodeGenTest::destroy,
        delete: |p0| unsafe {
            CodeGenTest::destroy(p0);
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
pub struct CodeGenTestCompareWrapperTest {
    pub base: CodeGenTest,
}

impl CodeGenTestCompareWrapperTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Who tests the testers?
        // If CompareWrapper is broken, then test expectations will be broken.
        let w_word32_equal = CompareWrapper::new(IrOpcodeValue::Word32Equal);
        let w_int32_less_than = CompareWrapper::new(IrOpcodeValue::Int32LessThan);
        let w_int32_less_than_or_equal = CompareWrapper::new(IrOpcodeValue::Int32LessThanOrEqual);
        let w_uint32_less_than = CompareWrapper::new(IrOpcodeValue::Uint32LessThan);
        let w_uint32_less_than_or_equal = CompareWrapper::new(IrOpcodeValue::Uint32LessThanOrEqual);
        let range = ValueHelper::int32_vector();
        for a in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int32_vector();
            for b in rt::values(range_2.begin(), range_2.end()) {
                check_eq_4!(a == b, w_word32_equal.int32_compare(a, b), c"a == b == wWord32Equal.Int32Compare(a, b)");
                check_eq_4!(
                    a < b,
                    w_int32_less_than.int32_compare(a, b),
                    c"a < b == wInt32LessThan.Int32Compare(a, b)"
                );
                check_eq_4!(
                    a <= b,
                    w_int32_less_than_or_equal.int32_compare(a, b),
                    c"a <= b == wInt32LessThanOrEqual.Int32Compare(a, b)"
                );
            }
        }
        let range_2 = ValueHelper::uint32_vector();
        for a in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::uint32_vector();
            for b in rt::values(range_3.begin(), range_3.end()) {
                check_eq_4!(
                    a == b,
                    w_word32_equal.int32_compare(a as i32, b as i32),
                    c"a == b == wWord32Equal.Int32Compare(a, b)"
                );
                check_eq_4!(
                    a < b,
                    w_uint32_less_than.int32_compare(a as i32, b as i32),
                    c"a < b == wUint32LessThan.Int32Compare(a, b)"
                );
                check_eq_4!(
                    a <= b,
                    w_uint32_less_than_or_equal.int32_compare(a as i32, b as i32),
                    c"a <= b == wUint32LessThanOrEqual.Int32Compare(a, b)"
                );
            }
        }
        check_eq_4!(true, w_word32_equal.int32_compare(0, 0), c"true == wWord32Equal.Int32Compare(0, 0)");
        check_eq_4!(true, w_word32_equal.int32_compare(257, 257), c"true == wWord32Equal.Int32Compare(257, 257)");
        check_eq_4!(
            true,
            w_word32_equal.int32_compare(65539, 65539),
            c"true == wWord32Equal.Int32Compare(65539, 65539)"
        );
        check_eq_4!(true, w_word32_equal.int32_compare(-1, -1), c"true == wWord32Equal.Int32Compare(-1, -1)");
        check_eq_4!(
            true,
            w_word32_equal.int32_compare(-1, -1),
            c"true == wWord32Equal.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq_4!(false, w_word32_equal.int32_compare(0, 1), c"false == wWord32Equal.Int32Compare(0, 1)");
        check_eq_4!(false, w_word32_equal.int32_compare(257, 256), c"false == wWord32Equal.Int32Compare(257, 256)");
        check_eq_4!(
            false,
            w_word32_equal.int32_compare(65539, 65537),
            c"false == wWord32Equal.Int32Compare(65539, 65537)"
        );
        check_eq_4!(false, w_word32_equal.int32_compare(-1, -2), c"false == wWord32Equal.Int32Compare(-1, -2)");
        check_eq_4!(
            false,
            w_word32_equal.int32_compare(-1, -2),
            c"false == wWord32Equal.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq_4!(false, w_int32_less_than.int32_compare(0, 0), c"false == wInt32LessThan.Int32Compare(0, 0)");
        check_eq_4!(
            false,
            w_int32_less_than.int32_compare(357, 357),
            c"false == wInt32LessThan.Int32Compare(357, 357)"
        );
        check_eq_4!(
            false,
            w_int32_less_than.int32_compare(75539, 75539),
            c"false == wInt32LessThan.Int32Compare(75539, 75539)"
        );
        check_eq_4!(false, w_int32_less_than.int32_compare(-1, -1), c"false == wInt32LessThan.Int32Compare(-1, -1)");
        check_eq_4!(
            false,
            w_int32_less_than.int32_compare(-1, -1),
            c"false == wInt32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq_4!(true, w_int32_less_than.int32_compare(0, 1), c"true == wInt32LessThan.Int32Compare(0, 1)");
        check_eq_4!(true, w_int32_less_than.int32_compare(456, 457), c"true == wInt32LessThan.Int32Compare(456, 457)");
        check_eq_4!(
            true,
            w_int32_less_than.int32_compare(85537, 85539),
            c"true == wInt32LessThan.Int32Compare(85537, 85539)"
        );
        check_eq_4!(true, w_int32_less_than.int32_compare(-2, -1), c"true == wInt32LessThan.Int32Compare(-2, -1)");
        check_eq_4!(
            true,
            w_int32_less_than.int32_compare(-2, -1),
            c"true == wInt32LessThan.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq_4!(false, w_int32_less_than.int32_compare(1, 0), c"false == wInt32LessThan.Int32Compare(1, 0)");
        check_eq_4!(
            false,
            w_int32_less_than.int32_compare(457, 456),
            c"false == wInt32LessThan.Int32Compare(457, 456)"
        );
        check_eq_4!(
            false,
            w_int32_less_than.int32_compare(85539, 85537),
            c"false == wInt32LessThan.Int32Compare(85539, 85537)"
        );
        check_eq_4!(false, w_int32_less_than.int32_compare(-1, -2), c"false == wInt32LessThan.Int32Compare(-1, -2)");
        check_eq_4!(
            false,
            w_int32_less_than.int32_compare(-1, -2),
            c"false == wInt32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(0, 0),
            c"true == wInt32LessThanOrEqual.Int32Compare(0, 0)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(357, 357),
            c"true == wInt32LessThanOrEqual.Int32Compare(357, 357)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(75539, 75539),
            c"true == wInt32LessThanOrEqual.Int32Compare(75539, 75539)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(-1, -1)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(0, 1),
            c"true == wInt32LessThanOrEqual.Int32Compare(0, 1)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(456, 457),
            c"true == wInt32LessThanOrEqual.Int32Compare(456, 457)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(85537, 85539),
            c"true == wInt32LessThanOrEqual.Int32Compare(85537, 85539)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(-2, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(-2, -1)"
        );
        check_eq_4!(
            true,
            w_int32_less_than_or_equal.int32_compare(-2, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq_4!(
            false,
            w_int32_less_than_or_equal.int32_compare(1, 0),
            c"false == wInt32LessThanOrEqual.Int32Compare(1, 0)"
        );
        check_eq_4!(
            false,
            w_int32_less_than_or_equal.int32_compare(457, 456),
            c"false == wInt32LessThanOrEqual.Int32Compare(457, 456)"
        );
        check_eq_4!(
            false,
            w_int32_less_than_or_equal.int32_compare(85539, 85537),
            c"false == wInt32LessThanOrEqual.Int32Compare(85539, 85537)"
        );
        check_eq_4!(
            false,
            w_int32_less_than_or_equal.int32_compare(-1, -2),
            c"false == wInt32LessThanOrEqual.Int32Compare(-1, -2)"
        );
        check_eq_4!(
            false,
            w_int32_less_than_or_equal.int32_compare(-1, -2),
            c"false == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        // Unsigned comparisons.
        check_eq_4!(false, w_uint32_less_than.int32_compare(0, 0), c"false == wUint32LessThan.Int32Compare(0, 0)");
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(357, 357),
            c"false == wUint32LessThan.Int32Compare(357, 357)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(75539, 75539),
            c"false == wUint32LessThan.Int32Compare(75539, 75539)"
        );
        check_eq_4!(false, w_uint32_less_than.int32_compare(-1, -1), c"false == wUint32LessThan.Int32Compare(-1, -1)");
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(-1, -1),
            c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(-1, 0),
            c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(-2999, 0),
            c"false == wUint32LessThan.Int32Compare(-2999, 0)"
        );
        check_eq_4!(true, w_uint32_less_than.int32_compare(0, 1), c"true == wUint32LessThan.Int32Compare(0, 1)");
        check_eq_4!(
            true,
            w_uint32_less_than.int32_compare(456, 457),
            c"true == wUint32LessThan.Int32Compare(456, 457)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than.int32_compare(85537, 85539),
            c"true == wUint32LessThan.Int32Compare(85537, 85539)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than.int32_compare(-11, -10),
            c"true == wUint32LessThan.Int32Compare(-11, -10)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than.int32_compare(-2, -1),
            c"true == wUint32LessThan.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than.int32_compare(0, -1),
            c"true == wUint32LessThan.Int32Compare(0, 0xFFFFFFFF)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than.int32_compare(0, -2996),
            c"true == wUint32LessThan.Int32Compare(0, -2996)"
        );
        check_eq_4!(false, w_uint32_less_than.int32_compare(1, 0), c"false == wUint32LessThan.Int32Compare(1, 0)");
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(457, 456),
            c"false == wUint32LessThan.Int32Compare(457, 456)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(85539, 85537),
            c"false == wUint32LessThan.Int32Compare(85539, 85537)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(-10, -21),
            c"false == wUint32LessThan.Int32Compare(-10, -21)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than.int32_compare(-1, -2),
            c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(0, 0),
            c"true == wUint32LessThanOrEqual.Int32Compare(0, 0)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(357, 357),
            c"true == wUint32LessThanOrEqual.Int32Compare(357, 357)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(75539, 75539),
            c"true == wUint32LessThanOrEqual.Int32Compare(75539, 75539)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wUint32LessThanOrEqual.Int32Compare(-1, -1)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(0, 1),
            c"true == wUint32LessThanOrEqual.Int32Compare(0, 1)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(456, 457),
            c"true == wUint32LessThanOrEqual.Int32Compare(456, 457)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(85537, 85539),
            c"true == wUint32LessThanOrEqual.Int32Compare(85537, 85539)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-300, -299),
            c"true == wUint32LessThanOrEqual.Int32Compare(-300, -299)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-300, -300),
            c"true == wUint32LessThanOrEqual.Int32Compare(-300, -300)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-2, -1),
            c"true == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq_4!(
            true,
            w_uint32_less_than_or_equal.int32_compare(0, -2995),
            c"true == wUint32LessThanOrEqual.Int32Compare(0, -2995)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than_or_equal.int32_compare(1, 0),
            c"false == wUint32LessThanOrEqual.Int32Compare(1, 0)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than_or_equal.int32_compare(457, 456),
            c"false == wUint32LessThanOrEqual.Int32Compare(457, 456)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than_or_equal.int32_compare(85539, 85537),
            c"false == wUint32LessThanOrEqual.Int32Compare(85539, 85537)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than_or_equal.int32_compare(-130, -170),
            c"false == wUint32LessThanOrEqual.Int32Compare(-130, -170)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than_or_equal.int32_compare(-1, -2),
            c"false == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq_4!(
            false,
            w_uint32_less_than_or_equal.int32_compare(-2997, 0),
            c"false == wUint32LessThanOrEqual.Int32Compare(-2997, 0)"
        );
        let w_float64_equal = CompareWrapper::new(IrOpcodeValue::Float64Equal);
        let w_float64_less_than = CompareWrapper::new(IrOpcodeValue::Float64LessThan);
        let w_float64_less_than_or_equal = CompareWrapper::new(IrOpcodeValue::Float64LessThanOrEqual);
        // Check NaN handling.
        let nan: f64 = f64::NAN;
        let inf: f64 = f64::INFINITY;
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(nan, 0.0),
            c"false == wFloat64Equal.Float64Compare(nan, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(nan, 1.0),
            c"false == wFloat64Equal.Float64Compare(nan, 1.0)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(nan, inf),
            c"false == wFloat64Equal.Float64Compare(nan, inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(nan, -inf),
            c"false == wFloat64Equal.Float64Compare(nan, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(nan, nan),
            c"false == wFloat64Equal.Float64Compare(nan, nan)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(0.0, nan),
            c"false == wFloat64Equal.Float64Compare(0.0, nan)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(1.0, nan),
            c"false == wFloat64Equal.Float64Compare(1.0, nan)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(inf, nan),
            c"false == wFloat64Equal.Float64Compare(inf, nan)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(-inf, nan),
            c"false == wFloat64Equal.Float64Compare(-inf, nan)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(nan, nan),
            c"false == wFloat64Equal.Float64Compare(nan, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(nan, 0.0),
            c"false == wFloat64LessThan.Float64Compare(nan, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(nan, 1.0),
            c"false == wFloat64LessThan.Float64Compare(nan, 1.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(nan, inf),
            c"false == wFloat64LessThan.Float64Compare(nan, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(nan, -inf),
            c"false == wFloat64LessThan.Float64Compare(nan, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(nan, nan),
            c"false == wFloat64LessThan.Float64Compare(nan, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(0.0, nan),
            c"false == wFloat64LessThan.Float64Compare(0.0, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(1.0, nan),
            c"false == wFloat64LessThan.Float64Compare(1.0, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, nan),
            c"false == wFloat64LessThan.Float64Compare(inf, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(-inf, nan),
            c"false == wFloat64LessThan.Float64Compare(-inf, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(nan, nan),
            c"false == wFloat64LessThan.Float64Compare(nan, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, 0.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, 1.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, 1.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(0.0, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(0.0, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(1.0, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(1.0, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(-inf, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(-inf, nan)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, nan)"
        );
        // Check inf handling.
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(inf, 0.0),
            c"false == wFloat64Equal.Float64Compare(inf, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(inf, 1.0),
            c"false == wFloat64Equal.Float64Compare(inf, 1.0)"
        );
        check_eq_4!(true, w_float64_equal.float64_compare(inf, inf), c"true == wFloat64Equal.Float64Compare(inf, inf)");
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(inf, -inf),
            c"false == wFloat64Equal.Float64Compare(inf, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(0.0, inf),
            c"false == wFloat64Equal.Float64Compare(0.0, inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(1.0, inf),
            c"false == wFloat64Equal.Float64Compare(1.0, inf)"
        );
        check_eq_4!(true, w_float64_equal.float64_compare(inf, inf), c"true == wFloat64Equal.Float64Compare(inf, inf)");
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(-inf, inf),
            c"false == wFloat64Equal.Float64Compare(-inf, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, 0.0),
            c"false == wFloat64LessThan.Float64Compare(inf, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, 1.0),
            c"false == wFloat64LessThan.Float64Compare(inf, 1.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, inf),
            c"false == wFloat64LessThan.Float64Compare(inf, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(inf, -inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(0.0, inf),
            c"true == wFloat64LessThan.Float64Compare(0.0, inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(1.0, inf),
            c"true == wFloat64LessThan.Float64Compare(1.0, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, inf),
            c"false == wFloat64LessThan.Float64Compare(inf, inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(-inf, inf),
            c"true == wFloat64LessThan.Float64Compare(-inf, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, 0.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, 1.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, 1.0)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(inf, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, -inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(0.0, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(0.0, inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(1.0, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(1.0, inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(inf, inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, inf)"
        );
        // Check -inf handling.
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(-inf, 0.0),
            c"false == wFloat64Equal.Float64Compare(-inf, 0.0)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(-inf, 1.0),
            c"false == wFloat64Equal.Float64Compare(-inf, 1.0)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(-inf, inf),
            c"false == wFloat64Equal.Float64Compare(-inf, inf)"
        );
        check_eq_4!(
            true,
            w_float64_equal.float64_compare(-inf, -inf),
            c"true == wFloat64Equal.Float64Compare(-inf, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(0.0, -inf),
            c"false == wFloat64Equal.Float64Compare(0.0, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(1.0, -inf),
            c"false == wFloat64Equal.Float64Compare(1.0, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(inf, -inf),
            c"false == wFloat64Equal.Float64Compare(inf, -inf)"
        );
        check_eq_4!(
            true,
            w_float64_equal.float64_compare(-inf, -inf),
            c"true == wFloat64Equal.Float64Compare(-inf, -inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(-inf, 0.0),
            c"true == wFloat64LessThan.Float64Compare(-inf, 0.0)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(-inf, 1.0),
            c"true == wFloat64LessThan.Float64Compare(-inf, 1.0)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(-inf, inf),
            c"true == wFloat64LessThan.Float64Compare(-inf, inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(-inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(-inf, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(0.0, -inf),
            c"false == wFloat64LessThan.Float64Compare(0.0, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(1.0, -inf),
            c"false == wFloat64LessThan.Float64Compare(1.0, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(inf, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(-inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(-inf, -inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, 0.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, 0.0)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, 1.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, 1.0)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, -inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(0.0, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(0.0, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(1.0, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(1.0, -inf)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, -inf)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, -inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, -inf)"
        );
        // Check basic values.
        check_eq_4!(true, w_float64_equal.float64_compare(0.0, 0.0), c"true == wFloat64Equal.Float64Compare(0, 0)");
        check_eq_4!(
            true,
            w_float64_equal.float64_compare(257.1, 257.1),
            c"true == wFloat64Equal.Float64Compare(257.1, 257.1)"
        );
        check_eq_4!(
            true,
            w_float64_equal.float64_compare(65539.1, 65539.1),
            c"true == wFloat64Equal.Float64Compare(65539.1, 65539.1)"
        );
        check_eq_4!(
            true,
            w_float64_equal.float64_compare(-1.1, -1.1),
            c"true == wFloat64Equal.Float64Compare(-1.1, -1.1)"
        );
        check_eq_4!(false, w_float64_equal.float64_compare(0.0, 1.0), c"false == wFloat64Equal.Float64Compare(0, 1)");
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(257.2, 256.2),
            c"false == wFloat64Equal.Float64Compare(257.2, 256.2)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(65539.2, 65537.2),
            c"false == wFloat64Equal.Float64Compare(65539.2, 65537.2)"
        );
        check_eq_4!(
            false,
            w_float64_equal.float64_compare(-1.2, -2.2),
            c"false == wFloat64Equal.Float64Compare(-1.2, -2.2)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(0.0, 0.0),
            c"false == wFloat64LessThan.Float64Compare(0, 0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(357.3, 357.3),
            c"false == wFloat64LessThan.Float64Compare(357.3, 357.3)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(75539.3, 75539.3),
            c"false == wFloat64LessThan.Float64Compare(75539.3, 75539.3)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(-1.3, -1.3),
            c"false == wFloat64LessThan.Float64Compare(-1.3, -1.3)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(0.0, 1.0),
            c"true == wFloat64LessThan.Float64Compare(0, 1)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(456.4, 457.4),
            c"true == wFloat64LessThan.Float64Compare(456.4, 457.4)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(85537.4, 85539.4),
            c"true == wFloat64LessThan.Float64Compare(85537.4, 85539.4)"
        );
        check_eq_4!(
            true,
            w_float64_less_than.float64_compare(-2.4, -1.4),
            c"true == wFloat64LessThan.Float64Compare(-2.4, -1.4)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(1.0, 0.0),
            c"false == wFloat64LessThan.Float64Compare(1, 0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(457.5, 456.5),
            c"false == wFloat64LessThan.Float64Compare(457.5, 456.5)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(85539.5, 85537.5),
            c"false == wFloat64LessThan.Float64Compare(85539.5, 85537.5)"
        );
        check_eq_4!(
            false,
            w_float64_less_than.float64_compare(-1.5, -2.5),
            c"false == wFloat64LessThan.Float64Compare(-1.5, -2.5)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(0.0, 0.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(0, 0)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(357.6, 357.6),
            c"true == wFloat64LessThanOrEqual.Float64Compare(357.6, 357.6)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(75539.6, 75539.6),
            c"true == wFloat64LessThanOrEqual.Float64Compare(75539.6, 75539.6)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-1.6, -1.6),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-1.6, -1.6)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(0.0, 1.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(0, 1)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(456.7, 457.7),
            c"true == wFloat64LessThanOrEqual.Float64Compare(456.7, 457.7)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(85537.7, 85539.7),
            c"true == wFloat64LessThanOrEqual.Float64Compare(85537.7, 85539.7)"
        );
        check_eq_4!(
            true,
            w_float64_less_than_or_equal.float64_compare(-2.7, -1.7),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-2.7, -1.7)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(1.0, 0.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(1, 0)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(457.8, 456.8),
            c"false == wFloat64LessThanOrEqual.Float64Compare(457.8, 456.8)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(85539.8, 85537.8),
            c"false == wFloat64LessThanOrEqual.Float64Compare(85539.8, 85537.8)"
        );
        check_eq_4!(
            false,
            w_float64_less_than_or_equal.float64_compare(-1.8, -2.8),
            c"false == wFloat64LessThanOrEqual.Float64Compare(-1.8, -2.8)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CompareWrapper".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                44,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrCodeGenTestCompareWrapperTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestCompareWrapperTest>,
                    UniquePtrCodeGenTestCompareWrapperTest,
                >(
                    TestFactoryImpl::<CodeGenTestCompareWrapperTest>::new_code_gen_test_compare_wrapper_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestCompareWrapperTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_COMPARE_WRAPPER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestCompareWrapperTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestCompareWrapperTest),
    pub delete: unsafe fn(*mut CodeGenTestCompareWrapperTest),
    pub set_up: unsafe fn(*mut CodeGenTestCompareWrapperTest),
    pub tear_down: unsafe fn(*mut CodeGenTestCompareWrapperTest),
    pub test_body: unsafe fn(*mut CodeGenTestCompareWrapperTest),
    pub setup: unsafe fn(*mut CodeGenTestCompareWrapperTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_COMPARE_WRAPPER_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestCompareWrapperTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestCompareWrapperTestVtable {
            destroy: CodeGenTestCompareWrapperTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestCompareWrapperTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestCompareWrapperTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestParametersEqualTest {
    pub base: CodeGenTest,
}

impl CodeGenTestParametersEqualTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        check_2!(p1, c"p1");
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        check_2!(p0, c"p0");
        let _cmp =
            cmp_eq_impl_ptr::<Node>(p0, RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0));
        rt::check!(_cmp, v8_fatal, c"p0 == m.Parameter(0)");
        let _cmp =
            cmp_eq_impl_ptr::<Node>(p1, RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1));
        rt::check!(_cmp, v8_fatal, c"p1 == m.Parameter(1)");
    }
}

pub static CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_parameters_equal_test_test_info() {
    *CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ParametersEqual".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                308,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                308,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                308,
            ),
            UniquePtrCodeGenTestParametersEqualTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestParametersEqualTest>,
                    UniquePtrCodeGenTestParametersEqualTest,
                >(
                    TestFactoryImpl::<CodeGenTestParametersEqualTest>::new_code_gen_test_parameters_equal_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestParametersEqualTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestParametersEqualTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestParametersEqualTest),
    pub delete: unsafe fn(*mut CodeGenTestParametersEqualTest),
    pub set_up: unsafe fn(*mut CodeGenTestParametersEqualTest),
    pub tear_down: unsafe fn(*mut CodeGenTestParametersEqualTest),
    pub test_body: unsafe fn(*mut CodeGenTestParametersEqualTest),
    pub setup: unsafe fn(*mut CodeGenTestParametersEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestParametersEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestParametersEqualTestVtable {
            destroy: CodeGenTestParametersEqualTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestParametersEqualTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestParametersEqualTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunEmptyTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        check_eq!(0, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"0 == m.Call()");
    }
}

pub static CODE_GEN_TEST_RUN_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_empty_test_test_info() {
    *CODE_GEN_TEST_RUN_EMPTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                319,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrCodeGenTestRunEmptyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunEmptyTest>,
                    UniquePtrCodeGenTestRunEmptyTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunEmptyTest>::new_code_gen_test_run_empty_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunEmptyTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunEmptyTest),
    pub delete: unsafe fn(*mut CodeGenTestRunEmptyTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunEmptyTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunEmptyTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunEmptyTest),
    pub setup: unsafe fn(*mut CodeGenTestRunEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunEmptyTestVtable {
            destroy: CodeGenTestRunEmptyTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunInt32ConstantsTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunInt32ConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                RawMachineAssembler::int32_constant(rt::base_after::<CallHelper<i32>, _, _>(m), i),
            );
            check_eq!(i, CallHelper::<i32>::call(m as *mut CallHelper<i32>), c"i == m.Call()");
        }
    }
}

pub static CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_int32_constants_test_test_info() {
    *CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunInt32Constants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                325,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                325,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                325,
            ),
            UniquePtrCodeGenTestRunInt32ConstantsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunInt32ConstantsTest>,
                    UniquePtrCodeGenTestRunInt32ConstantsTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunInt32ConstantsTest>::new_code_gen_test_run_int32_constants_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunInt32ConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunInt32ConstantsTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunInt32ConstantsTest),
    pub delete: unsafe fn(*mut CodeGenTestRunInt32ConstantsTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunInt32ConstantsTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunInt32ConstantsTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunInt32ConstantsTest),
    pub setup: unsafe fn(*mut CodeGenTestRunInt32ConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGenTestRunInt32ConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTestRunInt32ConstantsTestVtable {
        destroy: CodeGenTestRunInt32ConstantsTest::destroy,
        delete: |p0| unsafe {
            CodeGenTestRunInt32ConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGenTestRunInt32ConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunSmiConstantsTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunSmiConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {}
    }
}

pub static CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_smi_constants_test_test_info() {
    *CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunSmiConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                333,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrCodeGenTestRunSmiConstantsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunSmiConstantsTest>,
                    UniquePtrCodeGenTestRunSmiConstantsTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunSmiConstantsTest>::new_code_gen_test_run_smi_constants_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunSmiConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunSmiConstantsTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunSmiConstantsTest),
    pub delete: unsafe fn(*mut CodeGenTestRunSmiConstantsTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunSmiConstantsTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunSmiConstantsTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunSmiConstantsTest),
    pub setup: unsafe fn(*mut CodeGenTestRunSmiConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunSmiConstantsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunSmiConstantsTestVtable {
            destroy: CodeGenTestRunSmiConstantsTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunSmiConstantsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunSmiConstantsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunNumberConstantsTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunNumberConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            CodeGenTest::run_number_constant(this as *mut CodeGenTest, i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            CodeGenTest::run_number_constant(this as *mut CodeGenTest, i as f64);
        }
        let mut i: i32 = 1;
        while i < Smi::MAX_VALUE && i != 0 {
            CodeGenTest::run_number_constant(this as *mut CodeGenTest, i as f64);
            CodeGenTest::run_number_constant(this as *mut CodeGenTest, negate_with_wraparound(i) as f64);
            CodeGenTest::run_number_constant(this as *mut CodeGenTest, (i | 1) as f64);
            CodeGenTest::run_number_constant(this as *mut CodeGenTest, (i | 3) as f64);
            i = shl_with_wraparound_i32(i, 1);
        }
        CodeGenTest::run_number_constant(this as *mut CodeGenTest, Smi::MAX_VALUE as f64);
        CodeGenTest::run_number_constant(this as *mut CodeGenTest, (Smi::MAX_VALUE - 1) as f64);
        CodeGenTest::run_number_constant(this as *mut CodeGenTest, Smi::MIN_VALUE as f64);
        CodeGenTest::run_number_constant(this as *mut CodeGenTest, (Smi::MIN_VALUE + 1) as f64);
    }
}

pub static CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_number_constants_test_test_info() {
    *CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunNumberConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                351,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                351,
            ),
            UniquePtrCodeGenTestRunNumberConstantsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunNumberConstantsTest>,
                    UniquePtrCodeGenTestRunNumberConstantsTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunNumberConstantsTest>::new_code_gen_test_run_number_constants_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunNumberConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunNumberConstantsTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunNumberConstantsTest),
    pub delete: unsafe fn(*mut CodeGenTestRunNumberConstantsTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunNumberConstantsTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunNumberConstantsTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunNumberConstantsTest),
    pub setup: unsafe fn(*mut CodeGenTestRunNumberConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGenTestRunNumberConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTestRunNumberConstantsTestVtable {
        destroy: CodeGenTestRunNumberConstantsTest::destroy,
        delete: |p0| unsafe {
            CodeGenTestRunNumberConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGenTestRunNumberConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunEmptyStringTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunEmptyStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<TaggedObject>::construct_object(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<TaggedObject>, _, _>(m),
            RawMachineAssembler::string_constant(
                rt::base_after::<CallHelper<TaggedObject>, _, _>(m),
                c"empty".as_ptr(),
            ),
        );
        RawMachineAssemblerTester::<TaggedObject>::check_string(
            m,
            c"empty".as_ptr(),
            CallHelper::<TaggedObject>::call_object(m as *mut CallHelper<TaggedObject>),
        );
    }
}

pub static CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_empty_string_test_test_info() {
    *CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunEmptyString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                368,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                368,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                368,
            ),
            UniquePtrCodeGenTestRunEmptyStringTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunEmptyStringTest>,
                    UniquePtrCodeGenTestRunEmptyStringTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunEmptyStringTest>::new_code_gen_test_run_empty_string_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunEmptyStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunEmptyStringTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunEmptyStringTest),
    pub delete: unsafe fn(*mut CodeGenTestRunEmptyStringTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunEmptyStringTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunEmptyStringTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunEmptyStringTest),
    pub setup: unsafe fn(*mut CodeGenTestRunEmptyStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunEmptyStringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunEmptyStringTestVtable {
            destroy: CodeGenTestRunEmptyStringTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunEmptyStringTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunEmptyStringTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunHeapConstantTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunHeapConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<TaggedObject>::construct_object(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<TaggedObject>, _, _>(m),
            RawMachineAssembler::string_constant(
                rt::base_after::<CallHelper<TaggedObject>, _, _>(m),
                c"empty".as_ptr(),
            ),
        );
        RawMachineAssemblerTester::<TaggedObject>::check_string(
            m,
            c"empty".as_ptr(),
            CallHelper::<TaggedObject>::call_object(m as *mut CallHelper<TaggedObject>),
        );
    }
}

pub static CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_heap_constant_test_test_info() {
    *CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunHeapConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                374,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                374,
            ),
            UniquePtrCodeGenTestRunHeapConstantTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunHeapConstantTest>,
                    UniquePtrCodeGenTestRunHeapConstantTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunHeapConstantTest>::new_code_gen_test_run_heap_constant_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunHeapConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunHeapConstantTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunHeapConstantTest),
    pub delete: unsafe fn(*mut CodeGenTestRunHeapConstantTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunHeapConstantTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunHeapConstantTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunHeapConstantTest),
    pub setup: unsafe fn(*mut CodeGenTestRunHeapConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunHeapConstantTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunHeapConstantTestVtable {
            destroy: CodeGenTestRunHeapConstantTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunHeapConstantTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunHeapConstantTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunHeapNumberConstantTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunHeapNumberConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<*mut rt::c_void>::construct_void_ptr(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
            )
        );
        let number = Handle::<HeapObject>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
            Isolate::factory(RawMachineAssembler::isolate(rt::base_after::<CallHelper<*mut rt::c_void>, _, _>(m)))
                as *mut FactoryBase<Factory>,
            100.5,
        ));
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<*mut rt::c_void>, _, _>(m),
            RawMachineAssembler::heap_constant(rt::base_after::<CallHelper<*mut rt::c_void>, _, _>(m), number),
        );
        let result =
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(
                CallHelper::<*mut rt::c_void>::call_2(m as *mut CallHelper<*mut rt::c_void>) as usize,
            ));
        let _cmp = cmp_eq_impl_heap_object_heap_object(result, number.deref_heap_object());
        rt::check!(_cmp, v8_fatal, c"result == *number");
    }
}

pub static CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_heap_number_constant_test_test_info() {
    *CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunHeapNumberConstant".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 380)).0, get_type_id_code_gen_test(), SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(), 380), SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(), 380), UniquePtrCodeGenTestRunHeapNumberConstantTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CodeGenTestRunHeapNumberConstantTest>, UniquePtrCodeGenTestRunHeapNumberConstantTest>(TestFactoryImpl::<CodeGenTestRunHeapNumberConstantTest>::new_code_gen_test_run_heap_number_constant_test())).0) as *mut TestFactoryBase)
    };
}

impl CodeGenTestRunHeapNumberConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunHeapNumberConstantTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunHeapNumberConstantTest),
    pub delete: unsafe fn(*mut CodeGenTestRunHeapNumberConstantTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunHeapNumberConstantTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunHeapNumberConstantTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunHeapNumberConstantTest),
    pub setup: unsafe fn(*mut CodeGenTestRunHeapNumberConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGenTestRunHeapNumberConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTestRunHeapNumberConstantTestVtable {
        destroy: CodeGenTestRunHeapNumberConstantTest::destroy,
        delete: |p0| unsafe {
            CodeGenTestRunHeapNumberConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGenTestRunHeapNumberConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam1Test {
    pub base: CodeGenTest,
}

impl CodeGenTestRunParam1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32()
            )
        );
        RawMachineAssembler::return_(
            rt::base_after::<CallHelper<i32>, _, _>(m),
            RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
        );
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let result = CallHelper::<i32>::call_3(m as *mut CallHelper<i32>, i);
            check_eq!(i, result, c"i == result");
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param1_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunParam1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                389,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrCodeGenTestRunParam1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunParam1Test>,
                    UniquePtrCodeGenTestRunParam1Test,
                >(
                    TestFactoryImpl::<CodeGenTestRunParam1Test>::new_code_gen_test_run_param1_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunParam1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_PARAM1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam1TestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunParam1Test),
    pub delete: unsafe fn(*mut CodeGenTestRunParam1Test),
    pub set_up: unsafe fn(*mut CodeGenTestRunParam1Test),
    pub tear_down: unsafe fn(*mut CodeGenTestRunParam1Test),
    pub test_body: unsafe fn(*mut CodeGenTestRunParam1Test),
    pub setup: unsafe fn(*mut CodeGenTestRunParam1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_PARAM1_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunParam1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunParam1TestVtable {
            destroy: CodeGenTestRunParam1Test::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunParam1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunParam1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam2_1Test {
    pub base: CodeGenTest,
}

impl CodeGenTestRunParam2_1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        RawMachineAssembler::return_(rt::base_after::<CallHelper<i32>, _, _>(m), p0);
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let result = CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, i, -9999);
            check_eq!(i, result, c"i == result");
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM2_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param2_1_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM2_1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunParam2_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                400,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                400,
            ),
            UniquePtrCodeGenTestRunParam2_1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunParam2_1Test>,
                    UniquePtrCodeGenTestRunParam2_1Test,
                >(
                    TestFactoryImpl::<CodeGenTestRunParam2_1Test>::new_code_gen_test_run_param2_1_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunParam2_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_PARAM2_1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam2_1TestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunParam2_1Test),
    pub delete: unsafe fn(*mut CodeGenTestRunParam2_1Test),
    pub set_up: unsafe fn(*mut CodeGenTestRunParam2_1Test),
    pub tear_down: unsafe fn(*mut CodeGenTestRunParam2_1Test),
    pub test_body: unsafe fn(*mut CodeGenTestRunParam2_1Test),
    pub setup: unsafe fn(*mut CodeGenTestRunParam2_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_PARAM2_1_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunParam2_1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunParam2_1TestVtable {
            destroy: CodeGenTestRunParam2_1Test::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunParam2_1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunParam2_1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam2_2Test {
    pub base: CodeGenTest,
}

impl CodeGenTestRunParam2_2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_i32(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0);
        let p1 = RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1);
        RawMachineAssembler::return_(rt::base_after::<CallHelper<i32>, _, _>(m), p1);
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let result = CallHelper::<i32>::call_6::<i32>(m as *mut CallHelper<i32>, -7777, i);
            check_eq!(i, result, c"i == result");
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM2_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param2_2_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM2_2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunParam2_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                414,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                414,
            ),
            UniquePtrCodeGenTestRunParam2_2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunParam2_2Test>,
                    UniquePtrCodeGenTestRunParam2_2Test,
                >(
                    TestFactoryImpl::<CodeGenTestRunParam2_2Test>::new_code_gen_test_run_param2_2_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunParam2_2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_PARAM2_2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam2_2TestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunParam2_2Test),
    pub delete: unsafe fn(*mut CodeGenTestRunParam2_2Test),
    pub set_up: unsafe fn(*mut CodeGenTestRunParam2_2Test),
    pub tear_down: unsafe fn(*mut CodeGenTestRunParam2_2Test),
    pub test_body: unsafe fn(*mut CodeGenTestRunParam2_2Test),
    pub setup: unsafe fn(*mut CodeGenTestRunParam2_2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_PARAM2_2_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunParam2_2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunParam2_2TestVtable {
            destroy: CodeGenTestRunParam2_2Test::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunParam2_2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunParam2_2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam3Test {
    pub base: CodeGenTest,
}

impl CodeGenTestRunParam3Test {
    pub unsafe fn test_body(this: *mut Self) {
        for i in 0..3i32 {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_machine_type_machine_type_machine_type_3(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int32(),
                    MachineType::Int32(),
                    MachineType::Int32()
                )
            );
            let mut nodes: [*mut Node; 3] = [
                RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 0),
                RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 1),
                RawMachineAssembler::parameter(rt::base_after::<CallHelper<i32>, _, _>(m), 2),
            ];
            RawMachineAssembler::return_(
                rt::base_after::<CallHelper<i32>, _, _>(m),
                *(&raw mut nodes as *mut *mut Node).offset(i as isize),
            );
            let mut p: [i32; 3] = [-99, -77, -88];
            let range = ValueHelper::int32_vector();
            for j in rt::values(range.begin(), range.end()) {
                *(&raw mut p as *mut i32).offset(i as isize) = j;
                let result = CallHelper::<i32>::call_5::<i32, i32, i32>(m as *mut CallHelper<i32>, p[0], p[1], p[2]);
                check_eq!(j, result, c"j == result");
            }
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param3_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunParam3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                428,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                428,
            ),
            UniquePtrCodeGenTestRunParam3Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunParam3Test>,
                    UniquePtrCodeGenTestRunParam3Test,
                >(
                    TestFactoryImpl::<CodeGenTestRunParam3Test>::new_code_gen_test_run_param3_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunParam3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_PARAM3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunParam3TestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunParam3Test),
    pub delete: unsafe fn(*mut CodeGenTestRunParam3Test),
    pub set_up: unsafe fn(*mut CodeGenTestRunParam3Test),
    pub tear_down: unsafe fn(*mut CodeGenTestRunParam3Test),
    pub test_body: unsafe fn(*mut CodeGenTestRunParam3Test),
    pub setup: unsafe fn(*mut CodeGenTestRunParam3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_PARAM3_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunParam3TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunParam3TestVtable {
            destroy: CodeGenTestRunParam3Test::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunParam3Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunParam3Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunBinopTesterTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunBinopTesterTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            rt::local!(bt = Int32BinopTester::construct(m));
            BinopTester::<i32, false>::add_return(bt as *mut BinopTester<i32, false>, (*bt).base.param0);
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_eq!(
                    i,
                    BinopTester::<i32, false>::call(bt as *mut BinopTester<i32, false>, i, 777),
                    c"i == bt.call(i, 777)"
                );
            }
        }
        {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            rt::local!(bt = Int32BinopTester::construct(m));
            BinopTester::<i32, false>::add_return(bt as *mut BinopTester<i32, false>, (*bt).base.param1);
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_eq!(
                    i,
                    BinopTester::<i32, false>::call(bt as *mut BinopTester<i32, false>, 666, i),
                    c"i == bt.call(666, i)"
                );
            }
        }
        {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            rt::local!(bt = Float64BinopTester::construct(m));
            BinopTester::<f64, true>::add_return(bt as *mut BinopTester<f64, true>, (*bt).base.param0);
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_double_eq!(
                    i,
                    BinopTester::<f64, true>::call(bt as *mut BinopTester<f64, true>, i, 9.0),
                    c"DoubleWrapper(i) == DoubleWrapper(bt.call(i, 9.0))"
                );
            }
        }
        {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_i32(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            rt::local!(bt = Float64BinopTester::construct(m));
            BinopTester::<f64, true>::add_return(bt as *mut BinopTester<f64, true>, (*bt).base.param1);
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_double_eq!(
                    i,
                    BinopTester::<f64, true>::call(bt as *mut BinopTester<f64, true>, -11.25, i),
                    c"DoubleWrapper(i) == DoubleWrapper(bt.call(-11.25, i))"
                );
            }
        }
    }
}

pub static CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_binop_tester_test_test_info() {
    *CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunBinopTester".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                445,
            ))
            .0,
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                445,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(),
                445,
            ),
            UniquePtrCodeGenTestRunBinopTesterTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CodeGenTestRunBinopTesterTest>,
                    UniquePtrCodeGenTestRunBinopTesterTest,
                >(
                    TestFactoryImpl::<CodeGenTestRunBinopTesterTest>::new_code_gen_test_run_binop_tester_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CodeGenTestRunBinopTesterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) = rt::table!(CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunBinopTesterTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunBinopTesterTest),
    pub delete: unsafe fn(*mut CodeGenTestRunBinopTesterTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunBinopTesterTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunBinopTesterTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunBinopTesterTest),
    pub setup: unsafe fn(*mut CodeGenTestRunBinopTesterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_VTABLE: rt::Const<(rt::VTable<CodeGenTestRunBinopTesterTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeGenTestRunBinopTesterTestVtable {
            destroy: CodeGenTestRunBinopTesterTest::destroy,
            delete: |p0| unsafe {
                CodeGenTestRunBinopTesterTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CodeGenTestRunBinopTesterTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

// TODO(ahaas): run int64 tests on all platforms when supported.

pub unsafe fn add4(a: isize, b: isize, c: isize, d: isize) -> isize {
    // Operate on uint64_t values to avoid undefined behavior.
    a.wrapping_add(b).wrapping_add(c).wrapping_add(d)
}

pub unsafe fn add3(a: isize, b: isize, c: isize) -> isize { add4(a, b, c, 0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest {
    pub base: CodeGenTest,
}

impl CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_isize(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            BufferedRawMachineAssemblerTester::<isize>::return_isize(
                m,
                RawMachineAssembler::int64_constant(&raw mut (*m).base.base_raw_machine_assembler, 0x12500000000),
            );
            let _cmp = cmp_eq_impl_isize(0x12500000000, BufferedRawMachineAssemblerTester::<isize>::call_isize(m));
            rt::check!(_cmp, v8_fatal, c"0x12500000000 == m.Call()");
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<f64>::construct_machine_type_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Float64()
                )
            );
            BufferedRawMachineAssemblerTester::<f64>::return_f64(
                m,
                BufferedRawMachineAssemblerTester::<f64>::parameter(m, 0),
            );
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_double_eq!(
                    i,
                    BufferedRawMachineAssemblerTester::<f64>::call::<f64>(m, i),
                    c"DoubleWrapper(i) == DoubleWrapper(m.Call(i))"
                );
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_machine_type_zone(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            BufferedRawMachineAssemblerTester::<isize>::return_isize(
                m,
                RawMachineAssembler::int64_add(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    BufferedRawMachineAssemblerTester::<isize>::parameter(m, 0),
                    BufferedRawMachineAssemblerTester::<isize>::parameter(m, 1),
                ),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    let _cmp = cmp_eq_impl_isize(
                        add_with_wraparound_isize(i, j),
                        BufferedRawMachineAssemblerTester::<isize>::call_isize_2::<isize>(m, i, j),
                    );
                    rt::check!(_cmp, v8_fatal, c"base::AddWithWraparound(i, j) == m.Call(i, j)");
                    let _cmp = cmp_eq_impl_isize(
                        add_with_wraparound_isize(j, i),
                        BufferedRawMachineAssemblerTester::<isize>::call_isize_2::<isize>(m, j, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"base::AddWithWraparound(j, i) == m.Call(j, i)");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_machine_type_isolate(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            BufferedRawMachineAssemblerTester::<isize>::return_isize(
                m,
                RawMachineAssembler::int64_add(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    RawMachineAssembler::int64_add(
                        &raw mut (*m).base.base_raw_machine_assembler,
                        BufferedRawMachineAssemblerTester::<isize>::parameter(m, 0),
                        BufferedRawMachineAssemblerTester::<isize>::parameter(m, 1),
                    ),
                    BufferedRawMachineAssemblerTester::<isize>::parameter(m, 2),
                ),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    let _cmp = cmp_eq_impl_isize(
                        add3(i, i, j),
                        BufferedRawMachineAssemblerTester::<isize>::call_3::<isize>(m, i, i, j),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add3(i, i, j) == m.Call(i, i, j)");
                    let _cmp = cmp_eq_impl_isize(
                        add3(i, j, i),
                        BufferedRawMachineAssemblerTester::<isize>::call_3::<isize>(m, i, j, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add3(i, j, i) == m.Call(i, j, i)");
                    let _cmp = cmp_eq_impl_isize(
                        add3(j, i, i),
                        BufferedRawMachineAssemblerTester::<isize>::call_3::<isize>(m, j, i, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add3(j, i, i) == m.Call(j, i, i)");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_machine_type_isize(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            BufferedRawMachineAssemblerTester::<isize>::return_isize(
                m,
                RawMachineAssembler::int64_add(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    RawMachineAssembler::int64_add(
                        &raw mut (*m).base.base_raw_machine_assembler,
                        RawMachineAssembler::int64_add(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            BufferedRawMachineAssemblerTester::<isize>::parameter(m, 0),
                            BufferedRawMachineAssemblerTester::<isize>::parameter(m, 1),
                        ),
                        BufferedRawMachineAssemblerTester::<isize>::parameter(m, 2),
                    ),
                    BufferedRawMachineAssemblerTester::<isize>::parameter(m, 3),
                ),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    let _cmp = cmp_eq_impl_isize(
                        add4(i, i, i, j),
                        BufferedRawMachineAssemblerTester::<isize>::call_isize_isize(m, i, i, i, j),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add4(i, i, i, j) == m.Call(i, i, i, j)");
                    let _cmp = cmp_eq_impl_isize(
                        add4(i, i, j, i),
                        BufferedRawMachineAssemblerTester::<isize>::call_isize_isize(m, i, i, j, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add4(i, i, j, i) == m.Call(i, i, j, i)");
                    let _cmp = cmp_eq_impl_isize(
                        add4(i, j, i, i),
                        BufferedRawMachineAssemblerTester::<isize>::call_isize_isize(m, i, j, i, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add4(i, j, i, i) == m.Call(i, j, i, i)");
                    let _cmp = cmp_eq_impl_isize(
                        add4(j, i, i, i),
                        BufferedRawMachineAssemblerTester::<isize>::call_isize_isize(m, j, i, i, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"Add4(j, i, i, i) == m.Call(j, i, i, i)");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)
                )
            );
            let mut result: isize = 0;
            RawMachineAssembler::store(
                &raw mut (*m).base.base_raw_machine_assembler,
                machine_type_for_c_isize().representation(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::int64_constant(&raw mut (*m).base.base_raw_machine_assembler, 0x12500000000),
                WriteBarrierKind::NoWriteBarrier,
            );
            RawMachineAssembler::return_(
                &raw mut (*m).base.base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 0),
            );
            BufferedRawMachineAssemblerTesterVoid::call(m);
            let _cmp = cmp_eq_impl_isize(0x12500000000, result);
            rt::check!(_cmp, v8_fatal, c"0x12500000000 == result");
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_zone(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Float64()
                )
            );
            let mut result = 0.0f64;
            RawMachineAssembler::store(
                &raw mut (*m).base.base_raw_machine_assembler,
                machine_type_for_c_f64().representation(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut result as *mut rt::c_void,
                ),
                BufferedRawMachineAssemblerTesterVoid::parameter(m, 0),
                WriteBarrierKind::NoWriteBarrier,
            );
            RawMachineAssembler::return_(
                &raw mut (*m).base.base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 0),
            );
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                BufferedRawMachineAssemblerTesterVoid::call_f64(m, i);
                check_double_eq!(i, result, c"DoubleWrapper(i) == DoubleWrapper(result)");
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_isolate(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            let mut result: isize = 0;
            RawMachineAssembler::store(
                &raw mut (*m).base.base_raw_machine_assembler,
                machine_type_for_c_isize().representation(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::int64_add(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    BufferedRawMachineAssemblerTesterVoid::parameter(m, 0),
                    BufferedRawMachineAssemblerTesterVoid::parameter(m, 1),
                ),
                WriteBarrierKind::NoWriteBarrier,
            );
            RawMachineAssembler::return_(
                &raw mut (*m).base.base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 0),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    BufferedRawMachineAssemblerTesterVoid::call_void(m, i, j);
                    let _cmp = cmp_eq_impl_isize(add_with_wraparound_isize(i, j), result);
                    rt::check!(_cmp, v8_fatal, c"base::AddWithWraparound(i, j) == result");
                    BufferedRawMachineAssemblerTesterVoid::call_void(m, j, i);
                    let _cmp = cmp_eq_impl_isize(add_with_wraparound_isize(j, i), result);
                    rt::check!(_cmp, v8_fatal, c"base::AddWithWraparound(j, i) == result");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_void(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            let mut result: isize = 0;
            RawMachineAssembler::store(
                &raw mut (*m).base.base_raw_machine_assembler,
                machine_type_for_c_isize().representation(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::int64_add(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    RawMachineAssembler::int64_add(
                        &raw mut (*m).base.base_raw_machine_assembler,
                        BufferedRawMachineAssemblerTesterVoid::parameter(m, 0),
                        BufferedRawMachineAssemblerTesterVoid::parameter(m, 1),
                    ),
                    BufferedRawMachineAssemblerTesterVoid::parameter(m, 2),
                ),
                WriteBarrierKind::NoWriteBarrier,
            );
            RawMachineAssembler::return_(
                &raw mut (*m).base.base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 0),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    BufferedRawMachineAssemblerTesterVoid::call_isize_void(m, i, i, j);
                    let _cmp = cmp_eq_impl_isize(add3(i, i, j), result);
                    rt::check!(_cmp, v8_fatal, c"Add3(i, i, j) == result");
                    BufferedRawMachineAssemblerTesterVoid::call_isize_void(m, i, j, i);
                    let _cmp = cmp_eq_impl_isize(add3(i, j, i), result);
                    rt::check!(_cmp, v8_fatal, c"Add3(i, j, i) == result");
                    BufferedRawMachineAssemblerTesterVoid::call_isize_void(m, j, i, i);
                    let _cmp = cmp_eq_impl_isize(add3(j, i, i), result);
                    rt::check!(_cmp, v8_fatal, c"Add3(j, i, i) == result");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_machine_type(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            let mut result: isize = 0;
            RawMachineAssembler::store(
                &raw mut (*m).base.base_raw_machine_assembler,
                machine_type_for_c_isize().representation(),
                RawMachineAssembler::pointer_constant(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    &raw mut result as *mut rt::c_void,
                ),
                RawMachineAssembler::int64_add(
                    &raw mut (*m).base.base_raw_machine_assembler,
                    RawMachineAssembler::int64_add(
                        &raw mut (*m).base.base_raw_machine_assembler,
                        RawMachineAssembler::int64_add(
                            &raw mut (*m).base.base_raw_machine_assembler,
                            BufferedRawMachineAssemblerTesterVoid::parameter(m, 0),
                            BufferedRawMachineAssemblerTesterVoid::parameter(m, 1),
                        ),
                        BufferedRawMachineAssemblerTesterVoid::parameter(m, 2),
                    ),
                    BufferedRawMachineAssemblerTesterVoid::parameter(m, 3),
                ),
                WriteBarrierKind::NoWriteBarrier,
            );
            RawMachineAssembler::return_(
                &raw mut (*m).base.base_raw_machine_assembler,
                RawMachineAssembler::int32_constant(&raw mut (*m).base.base_raw_machine_assembler, 0),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    BufferedRawMachineAssemblerTesterVoid::call_isize_isize(m, i, i, i, j);
                    let _cmp = cmp_eq_impl_isize(add4(i, i, i, j), result);
                    rt::check!(_cmp, v8_fatal, c"Add4(i, i, i, j) == result");
                    BufferedRawMachineAssemblerTesterVoid::call_isize_isize(m, i, i, j, i);
                    let _cmp = cmp_eq_impl_isize(add4(i, i, j, i), result);
                    rt::check!(_cmp, v8_fatal, c"Add4(i, i, j, i) == result");
                    BufferedRawMachineAssemblerTesterVoid::call_isize_isize(m, i, j, i, i);
                    let _cmp = cmp_eq_impl_isize(add4(i, j, i, i), result);
                    rt::check!(_cmp, v8_fatal, c"Add4(i, j, i, i) == result");
                    BufferedRawMachineAssemblerTesterVoid::call_isize_isize(m, j, i, i, i);
                    let _cmp = cmp_eq_impl_isize(add4(j, i, i, i), result);
                    rt::check!(_cmp, v8_fatal, c"Add4(j, i, i, i) == result");
                }
            }
        }
    }
}

pub static CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_buffered_raw_machine_assembler_tester_tester_test_test_info() {
    *CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CodeGenTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunBufferedRawMachineAssemblerTesterTester".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 495)).0, get_type_id_code_gen_test(), SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(), 495), SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".as_ptr(), 495), UniquePtrCodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest>, UniquePtrCodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest>(TestFactoryImpl::<CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest>::new_code_gen_test_run_buffered_raw_machine_assembler_tester_tester_test())).0) as *mut TestFactoryBase)
    };
}

impl CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeGenTest::construct(this as *mut CodeGenTest);
        *(this as *mut *const rt::Table) =
            rt::table!(CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeGenTest::destroy(this as *mut CodeGenTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTestVtable {
    pub destroy: unsafe fn(*mut CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest),
    pub delete: unsafe fn(*mut CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest),
    pub set_up: unsafe fn(*mut CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest),
    pub tear_down: unsafe fn(*mut CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest),
    pub test_body: unsafe fn(*mut CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest),
    pub setup:
        unsafe fn(*mut CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTestVtable {
        destroy: CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest::destroy,
        delete: |p0| unsafe {
            CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
