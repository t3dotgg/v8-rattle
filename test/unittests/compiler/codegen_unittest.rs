// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/codegen-unittest.cc

use std::ptr;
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
use crate::src::base::logging::{check_2, check_eq, v8_fatal};
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::overflowing_math::{add_with_wraparound_isize, shl_with_wraparound_i32};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::test_::common::c_signature::{machine_type_for_c_f64, machine_type_for_c_isize};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq};
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, BufferedRawMachineAssemblerTesterVoid, CompareWrapper, Float64BinopTester,
    Int32BinopTester, RawMachineAssemblerTester,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_heap_object_heap_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_code_gen_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(CodeGenTest, base: TestWithIsolateAndZone);

impl CodeGenTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn run_number_constant(&self, v: f64) {
        rt::object!(
            m = RawMachineAssemblerTester::<TaggedObject>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        // TODO(dcarney): on x64 Smis are generated with the SmiConstantRegister
        let number = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler).isolate().factory().new_number_young(v),
        );
        if is_smi_object(number.deref_object()) {
            return;
        }
        rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler)
            .return_(rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler).number_constant(v));
        let result = m.call_object();
        m.check_number(v, result);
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
    type_info: ptr::null(),
    slots: CodeGenTestVtable {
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
pub struct CodeGenTestCompareWrapperTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestCompareWrapperTest, base: CodeGenTest);

impl CodeGenTestCompareWrapperTest {
    pub unsafe fn test_body(&self) {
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
                check_eq!((a == b), w_word32_equal.int32_compare(a, b), c"a == b == wWord32Equal.Int32Compare(a, b)");
                check_eq!(
                    (a < b),
                    w_int32_less_than.int32_compare(a, b),
                    c"a < b == wInt32LessThan.Int32Compare(a, b)"
                );
                check_eq!(
                    (a <= b),
                    w_int32_less_than_or_equal.int32_compare(a, b),
                    c"a <= b == wInt32LessThanOrEqual.Int32Compare(a, b)"
                );
            }
        }
        let range_2 = ValueHelper::uint32_vector();
        for a in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::uint32_vector();
            for b in rt::values(range_3.begin(), range_3.end()) {
                check_eq!(
                    (a == b),
                    w_word32_equal.int32_compare(a as i32, b as i32),
                    c"a == b == wWord32Equal.Int32Compare(a, b)"
                );
                check_eq!(
                    (a < b),
                    w_uint32_less_than.int32_compare(a as i32, b as i32),
                    c"a < b == wUint32LessThan.Int32Compare(a, b)"
                );
                check_eq!(
                    (a <= b),
                    w_uint32_less_than_or_equal.int32_compare(a as i32, b as i32),
                    c"a <= b == wUint32LessThanOrEqual.Int32Compare(a, b)"
                );
            }
        }
        check_eq!(true, w_word32_equal.int32_compare(0, 0), c"true == wWord32Equal.Int32Compare(0, 0)");
        check_eq!(true, w_word32_equal.int32_compare(257, 257), c"true == wWord32Equal.Int32Compare(257, 257)");
        check_eq!(true, w_word32_equal.int32_compare(65539, 65539), c"true == wWord32Equal.Int32Compare(65539, 65539)");
        check_eq!(true, w_word32_equal.int32_compare(-1, -1), c"true == wWord32Equal.Int32Compare(-1, -1)");
        check_eq!(
            true,
            w_word32_equal.int32_compare(-1, -1),
            c"true == wWord32Equal.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq!(false, w_word32_equal.int32_compare(0, 1), c"false == wWord32Equal.Int32Compare(0, 1)");
        check_eq!(false, w_word32_equal.int32_compare(257, 256), c"false == wWord32Equal.Int32Compare(257, 256)");
        check_eq!(
            false,
            w_word32_equal.int32_compare(65539, 65537),
            c"false == wWord32Equal.Int32Compare(65539, 65537)"
        );
        check_eq!(false, w_word32_equal.int32_compare(-1, -2), c"false == wWord32Equal.Int32Compare(-1, -2)");
        check_eq!(
            false,
            w_word32_equal.int32_compare(-1, -2),
            c"false == wWord32Equal.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq!(false, w_int32_less_than.int32_compare(0, 0), c"false == wInt32LessThan.Int32Compare(0, 0)");
        check_eq!(false, w_int32_less_than.int32_compare(357, 357), c"false == wInt32LessThan.Int32Compare(357, 357)");
        check_eq!(
            false,
            w_int32_less_than.int32_compare(75539, 75539),
            c"false == wInt32LessThan.Int32Compare(75539, 75539)"
        );
        check_eq!(false, w_int32_less_than.int32_compare(-1, -1), c"false == wInt32LessThan.Int32Compare(-1, -1)");
        check_eq!(
            false,
            w_int32_less_than.int32_compare(-1, -1),
            c"false == wInt32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq!(true, w_int32_less_than.int32_compare(0, 1), c"true == wInt32LessThan.Int32Compare(0, 1)");
        check_eq!(true, w_int32_less_than.int32_compare(456, 457), c"true == wInt32LessThan.Int32Compare(456, 457)");
        check_eq!(
            true,
            w_int32_less_than.int32_compare(85537, 85539),
            c"true == wInt32LessThan.Int32Compare(85537, 85539)"
        );
        check_eq!(true, w_int32_less_than.int32_compare(-2, -1), c"true == wInt32LessThan.Int32Compare(-2, -1)");
        check_eq!(
            true,
            w_int32_less_than.int32_compare(-2, -1),
            c"true == wInt32LessThan.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq!(false, w_int32_less_than.int32_compare(1, 0), c"false == wInt32LessThan.Int32Compare(1, 0)");
        check_eq!(false, w_int32_less_than.int32_compare(457, 456), c"false == wInt32LessThan.Int32Compare(457, 456)");
        check_eq!(
            false,
            w_int32_less_than.int32_compare(85539, 85537),
            c"false == wInt32LessThan.Int32Compare(85539, 85537)"
        );
        check_eq!(false, w_int32_less_than.int32_compare(-1, -2), c"false == wInt32LessThan.Int32Compare(-1, -2)");
        check_eq!(
            false,
            w_int32_less_than.int32_compare(-1, -2),
            c"false == wInt32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(0, 0),
            c"true == wInt32LessThanOrEqual.Int32Compare(0, 0)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(357, 357),
            c"true == wInt32LessThanOrEqual.Int32Compare(357, 357)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(75539, 75539),
            c"true == wInt32LessThanOrEqual.Int32Compare(75539, 75539)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(-1, -1)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(0, 1),
            c"true == wInt32LessThanOrEqual.Int32Compare(0, 1)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(456, 457),
            c"true == wInt32LessThanOrEqual.Int32Compare(456, 457)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(85537, 85539),
            c"true == wInt32LessThanOrEqual.Int32Compare(85537, 85539)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(-2, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(-2, -1)"
        );
        check_eq!(
            true,
            w_int32_less_than_or_equal.int32_compare(-2, -1),
            c"true == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq!(
            false,
            w_int32_less_than_or_equal.int32_compare(1, 0),
            c"false == wInt32LessThanOrEqual.Int32Compare(1, 0)"
        );
        check_eq!(
            false,
            w_int32_less_than_or_equal.int32_compare(457, 456),
            c"false == wInt32LessThanOrEqual.Int32Compare(457, 456)"
        );
        check_eq!(
            false,
            w_int32_less_than_or_equal.int32_compare(85539, 85537),
            c"false == wInt32LessThanOrEqual.Int32Compare(85539, 85537)"
        );
        check_eq!(
            false,
            w_int32_less_than_or_equal.int32_compare(-1, -2),
            c"false == wInt32LessThanOrEqual.Int32Compare(-1, -2)"
        );
        check_eq!(
            false,
            w_int32_less_than_or_equal.int32_compare(-1, -2),
            c"false == wInt32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        // Unsigned comparisons.
        check_eq!(false, w_uint32_less_than.int32_compare(0, 0), c"false == wUint32LessThan.Int32Compare(0, 0)");
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(357, 357),
            c"false == wUint32LessThan.Int32Compare(357, 357)"
        );
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(75539, 75539),
            c"false == wUint32LessThan.Int32Compare(75539, 75539)"
        );
        check_eq!(false, w_uint32_less_than.int32_compare(-1, -1), c"false == wUint32LessThan.Int32Compare(-1, -1)");
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(-1, -1),
            c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(-1, 0),
            c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0)"
        );
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(-2999, 0),
            c"false == wUint32LessThan.Int32Compare(-2999, 0)"
        );
        check_eq!(true, w_uint32_less_than.int32_compare(0, 1), c"true == wUint32LessThan.Int32Compare(0, 1)");
        check_eq!(true, w_uint32_less_than.int32_compare(456, 457), c"true == wUint32LessThan.Int32Compare(456, 457)");
        check_eq!(
            true,
            w_uint32_less_than.int32_compare(85537, 85539),
            c"true == wUint32LessThan.Int32Compare(85537, 85539)"
        );
        check_eq!(true, w_uint32_less_than.int32_compare(-11, -10), c"true == wUint32LessThan.Int32Compare(-11, -10)");
        check_eq!(
            true,
            w_uint32_less_than.int32_compare(-2, -1),
            c"true == wUint32LessThan.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq!(
            true,
            w_uint32_less_than.int32_compare(0, -1),
            c"true == wUint32LessThan.Int32Compare(0, 0xFFFFFFFF)"
        );
        check_eq!(true, w_uint32_less_than.int32_compare(0, -2996), c"true == wUint32LessThan.Int32Compare(0, -2996)");
        check_eq!(false, w_uint32_less_than.int32_compare(1, 0), c"false == wUint32LessThan.Int32Compare(1, 0)");
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(457, 456),
            c"false == wUint32LessThan.Int32Compare(457, 456)"
        );
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(85539, 85537),
            c"false == wUint32LessThan.Int32Compare(85539, 85537)"
        );
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(-10, -21),
            c"false == wUint32LessThan.Int32Compare(-10, -21)"
        );
        check_eq!(
            false,
            w_uint32_less_than.int32_compare(-1, -2),
            c"false == wUint32LessThan.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(0, 0),
            c"true == wUint32LessThanOrEqual.Int32Compare(0, 0)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(357, 357),
            c"true == wUint32LessThanOrEqual.Int32Compare(357, 357)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(75539, 75539),
            c"true == wUint32LessThanOrEqual.Int32Compare(75539, 75539)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wUint32LessThanOrEqual.Int32Compare(-1, -1)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-1, -1),
            c"true == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFF)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(0, 1),
            c"true == wUint32LessThanOrEqual.Int32Compare(0, 1)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(456, 457),
            c"true == wUint32LessThanOrEqual.Int32Compare(456, 457)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(85537, 85539),
            c"true == wUint32LessThanOrEqual.Int32Compare(85537, 85539)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-300, -299),
            c"true == wUint32LessThanOrEqual.Int32Compare(-300, -299)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-300, -300),
            c"true == wUint32LessThanOrEqual.Int32Compare(-300, -300)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(-2, -1),
            c"true == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFE, 0xFFFFFFFF)"
        );
        check_eq!(
            true,
            w_uint32_less_than_or_equal.int32_compare(0, -2995),
            c"true == wUint32LessThanOrEqual.Int32Compare(0, -2995)"
        );
        check_eq!(
            false,
            w_uint32_less_than_or_equal.int32_compare(1, 0),
            c"false == wUint32LessThanOrEqual.Int32Compare(1, 0)"
        );
        check_eq!(
            false,
            w_uint32_less_than_or_equal.int32_compare(457, 456),
            c"false == wUint32LessThanOrEqual.Int32Compare(457, 456)"
        );
        check_eq!(
            false,
            w_uint32_less_than_or_equal.int32_compare(85539, 85537),
            c"false == wUint32LessThanOrEqual.Int32Compare(85539, 85537)"
        );
        check_eq!(
            false,
            w_uint32_less_than_or_equal.int32_compare(-130, -170),
            c"false == wUint32LessThanOrEqual.Int32Compare(-130, -170)"
        );
        check_eq!(
            false,
            w_uint32_less_than_or_equal.int32_compare(-1, -2),
            c"false == wUint32LessThanOrEqual.Int32Compare(0xFFFFFFFF, 0xFFFFFFFE)"
        );
        check_eq!(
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
        check_eq!(false, w_float64_equal.float64_compare(nan, 0.0), c"false == wFloat64Equal.Float64Compare(nan, 0.0)");
        check_eq!(false, w_float64_equal.float64_compare(nan, 1.0), c"false == wFloat64Equal.Float64Compare(nan, 1.0)");
        check_eq!(false, w_float64_equal.float64_compare(nan, inf), c"false == wFloat64Equal.Float64Compare(nan, inf)");
        check_eq!(
            false,
            w_float64_equal.float64_compare(nan, -inf),
            c"false == wFloat64Equal.Float64Compare(nan, -inf)"
        );
        check_eq!(false, w_float64_equal.float64_compare(nan, nan), c"false == wFloat64Equal.Float64Compare(nan, nan)");
        check_eq!(false, w_float64_equal.float64_compare(0.0, nan), c"false == wFloat64Equal.Float64Compare(0.0, nan)");
        check_eq!(false, w_float64_equal.float64_compare(1.0, nan), c"false == wFloat64Equal.Float64Compare(1.0, nan)");
        check_eq!(false, w_float64_equal.float64_compare(inf, nan), c"false == wFloat64Equal.Float64Compare(inf, nan)");
        check_eq!(
            false,
            w_float64_equal.float64_compare(-inf, nan),
            c"false == wFloat64Equal.Float64Compare(-inf, nan)"
        );
        check_eq!(false, w_float64_equal.float64_compare(nan, nan), c"false == wFloat64Equal.Float64Compare(nan, nan)");
        check_eq!(
            false,
            w_float64_less_than.float64_compare(nan, 0.0),
            c"false == wFloat64LessThan.Float64Compare(nan, 0.0)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(nan, 1.0),
            c"false == wFloat64LessThan.Float64Compare(nan, 1.0)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(nan, inf),
            c"false == wFloat64LessThan.Float64Compare(nan, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(nan, -inf),
            c"false == wFloat64LessThan.Float64Compare(nan, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(nan, nan),
            c"false == wFloat64LessThan.Float64Compare(nan, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(0.0, nan),
            c"false == wFloat64LessThan.Float64Compare(0.0, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(1.0, nan),
            c"false == wFloat64LessThan.Float64Compare(1.0, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, nan),
            c"false == wFloat64LessThan.Float64Compare(inf, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(-inf, nan),
            c"false == wFloat64LessThan.Float64Compare(-inf, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(nan, nan),
            c"false == wFloat64LessThan.Float64Compare(nan, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, 0.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, 0.0)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, 1.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, 1.0)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(0.0, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(0.0, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(1.0, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(1.0, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(-inf, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(-inf, nan)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(nan, nan),
            c"false == wFloat64LessThanOrEqual.Float64Compare(nan, nan)"
        );
        // Check inf handling.
        check_eq!(false, w_float64_equal.float64_compare(inf, 0.0), c"false == wFloat64Equal.Float64Compare(inf, 0.0)");
        check_eq!(false, w_float64_equal.float64_compare(inf, 1.0), c"false == wFloat64Equal.Float64Compare(inf, 1.0)");
        check_eq!(true, w_float64_equal.float64_compare(inf, inf), c"true == wFloat64Equal.Float64Compare(inf, inf)");
        check_eq!(
            false,
            w_float64_equal.float64_compare(inf, -inf),
            c"false == wFloat64Equal.Float64Compare(inf, -inf)"
        );
        check_eq!(false, w_float64_equal.float64_compare(0.0, inf), c"false == wFloat64Equal.Float64Compare(0.0, inf)");
        check_eq!(false, w_float64_equal.float64_compare(1.0, inf), c"false == wFloat64Equal.Float64Compare(1.0, inf)");
        check_eq!(true, w_float64_equal.float64_compare(inf, inf), c"true == wFloat64Equal.Float64Compare(inf, inf)");
        check_eq!(
            false,
            w_float64_equal.float64_compare(-inf, inf),
            c"false == wFloat64Equal.Float64Compare(-inf, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, 0.0),
            c"false == wFloat64LessThan.Float64Compare(inf, 0.0)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, 1.0),
            c"false == wFloat64LessThan.Float64Compare(inf, 1.0)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, inf),
            c"false == wFloat64LessThan.Float64Compare(inf, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(inf, -inf)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(0.0, inf),
            c"true == wFloat64LessThan.Float64Compare(0.0, inf)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(1.0, inf),
            c"true == wFloat64LessThan.Float64Compare(1.0, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, inf),
            c"false == wFloat64LessThan.Float64Compare(inf, inf)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(-inf, inf),
            c"true == wFloat64LessThan.Float64Compare(-inf, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, 0.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, 0.0)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, 1.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, 1.0)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(inf, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, -inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(0.0, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(0.0, inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(1.0, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(1.0, inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(inf, inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, inf)"
        );
        // Check -inf handling.
        check_eq!(
            false,
            w_float64_equal.float64_compare(-inf, 0.0),
            c"false == wFloat64Equal.Float64Compare(-inf, 0.0)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(-inf, 1.0),
            c"false == wFloat64Equal.Float64Compare(-inf, 1.0)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(-inf, inf),
            c"false == wFloat64Equal.Float64Compare(-inf, inf)"
        );
        check_eq!(
            true,
            w_float64_equal.float64_compare(-inf, -inf),
            c"true == wFloat64Equal.Float64Compare(-inf, -inf)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(0.0, -inf),
            c"false == wFloat64Equal.Float64Compare(0.0, -inf)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(1.0, -inf),
            c"false == wFloat64Equal.Float64Compare(1.0, -inf)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(inf, -inf),
            c"false == wFloat64Equal.Float64Compare(inf, -inf)"
        );
        check_eq!(
            true,
            w_float64_equal.float64_compare(-inf, -inf),
            c"true == wFloat64Equal.Float64Compare(-inf, -inf)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(-inf, 0.0),
            c"true == wFloat64LessThan.Float64Compare(-inf, 0.0)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(-inf, 1.0),
            c"true == wFloat64LessThan.Float64Compare(-inf, 1.0)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(-inf, inf),
            c"true == wFloat64LessThan.Float64Compare(-inf, inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(-inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(-inf, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(0.0, -inf),
            c"false == wFloat64LessThan.Float64Compare(0.0, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(1.0, -inf),
            c"false == wFloat64LessThan.Float64Compare(1.0, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(inf, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(-inf, -inf),
            c"false == wFloat64LessThan.Float64Compare(-inf, -inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, 0.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, 0.0)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, 1.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, 1.0)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, -inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(0.0, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(0.0, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(1.0, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(1.0, -inf)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(inf, -inf),
            c"false == wFloat64LessThanOrEqual.Float64Compare(inf, -inf)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-inf, -inf),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-inf, -inf)"
        );
        // Check basic values.
        check_eq!(true, w_float64_equal.float64_compare(0.0, 0.0), c"true == wFloat64Equal.Float64Compare(0, 0)");
        check_eq!(
            true,
            w_float64_equal.float64_compare(257.1, 257.1),
            c"true == wFloat64Equal.Float64Compare(257.1, 257.1)"
        );
        check_eq!(
            true,
            w_float64_equal.float64_compare(65539.1, 65539.1),
            c"true == wFloat64Equal.Float64Compare(65539.1, 65539.1)"
        );
        check_eq!(
            true,
            w_float64_equal.float64_compare(-1.1, -1.1),
            c"true == wFloat64Equal.Float64Compare(-1.1, -1.1)"
        );
        check_eq!(false, w_float64_equal.float64_compare(0.0, 1.0), c"false == wFloat64Equal.Float64Compare(0, 1)");
        check_eq!(
            false,
            w_float64_equal.float64_compare(257.2, 256.2),
            c"false == wFloat64Equal.Float64Compare(257.2, 256.2)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(65539.2, 65537.2),
            c"false == wFloat64Equal.Float64Compare(65539.2, 65537.2)"
        );
        check_eq!(
            false,
            w_float64_equal.float64_compare(-1.2, -2.2),
            c"false == wFloat64Equal.Float64Compare(-1.2, -2.2)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(0.0, 0.0),
            c"false == wFloat64LessThan.Float64Compare(0, 0)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(357.3, 357.3),
            c"false == wFloat64LessThan.Float64Compare(357.3, 357.3)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(75539.3, 75539.3),
            c"false == wFloat64LessThan.Float64Compare(75539.3, 75539.3)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(-1.3, -1.3),
            c"false == wFloat64LessThan.Float64Compare(-1.3, -1.3)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(0.0, 1.0),
            c"true == wFloat64LessThan.Float64Compare(0, 1)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(456.4, 457.4),
            c"true == wFloat64LessThan.Float64Compare(456.4, 457.4)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(85537.4, 85539.4),
            c"true == wFloat64LessThan.Float64Compare(85537.4, 85539.4)"
        );
        check_eq!(
            true,
            w_float64_less_than.float64_compare(-2.4, -1.4),
            c"true == wFloat64LessThan.Float64Compare(-2.4, -1.4)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(1.0, 0.0),
            c"false == wFloat64LessThan.Float64Compare(1, 0)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(457.5, 456.5),
            c"false == wFloat64LessThan.Float64Compare(457.5, 456.5)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(85539.5, 85537.5),
            c"false == wFloat64LessThan.Float64Compare(85539.5, 85537.5)"
        );
        check_eq!(
            false,
            w_float64_less_than.float64_compare(-1.5, -2.5),
            c"false == wFloat64LessThan.Float64Compare(-1.5, -2.5)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(0.0, 0.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(0, 0)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(357.6, 357.6),
            c"true == wFloat64LessThanOrEqual.Float64Compare(357.6, 357.6)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(75539.6, 75539.6),
            c"true == wFloat64LessThanOrEqual.Float64Compare(75539.6, 75539.6)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-1.6, -1.6),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-1.6, -1.6)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(0.0, 1.0),
            c"true == wFloat64LessThanOrEqual.Float64Compare(0, 1)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(456.7, 457.7),
            c"true == wFloat64LessThanOrEqual.Float64Compare(456.7, 457.7)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(85537.7, 85539.7),
            c"true == wFloat64LessThanOrEqual.Float64Compare(85537.7, 85539.7)"
        );
        check_eq!(
            true,
            w_float64_less_than_or_equal.float64_compare(-2.7, -1.7),
            c"true == wFloat64LessThanOrEqual.Float64Compare(-2.7, -1.7)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(1.0, 0.0),
            c"false == wFloat64LessThanOrEqual.Float64Compare(1, 0)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(457.8, 456.8),
            c"false == wFloat64LessThanOrEqual.Float64Compare(457.8, 456.8)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(85539.8, 85537.8),
            c"false == wFloat64LessThanOrEqual.Float64Compare(85539.8, 85537.8)"
        );
        check_eq!(
            false,
            w_float64_less_than_or_equal.float64_compare(-1.8, -2.8),
            c"false == wFloat64LessThanOrEqual.Float64Compare(-1.8, -2.8)"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CompareWrapper".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    44,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                44,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                44,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestCompareWrapperTest>(
                    TestFactoryImpl::<CodeGenTestCompareWrapperTest>::new_code_gen_test_compare_wrapper_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestCompareWrapperTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_COMPARE_WRAPPER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestCompareWrapperTestVtable {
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
pub struct CodeGenTestParametersEqualTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestParametersEqualTest, base: CodeGenTest);

impl CodeGenTestParametersEqualTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(1);
        check_2!(p1, c"p1");
        let p0 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0);
        check_2!(p0, c"p0");
        check_eq!(p0, rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0), c"p0 == m.Parameter(0)");
        check_eq!(p1, rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(1), c"p1 == m.Parameter(1)");
    }
}

pub static CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_parameters_equal_test_test_info() {
    *CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ParametersEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    308,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                308,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                308,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestParametersEqualTest>(
                    TestFactoryImpl::<CodeGenTestParametersEqualTest>::new_code_gen_test_parameters_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestParametersEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_PARAMETERS_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestParametersEqualTestVtable {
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
pub struct CodeGenTestRunEmptyTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunEmptyTest, base: CodeGenTest);

impl CodeGenTestRunEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
            .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(0));
        check_eq!(0, m.call(), c"0 == m.Call()");
    }
}

pub static CODE_GEN_TEST_RUN_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_empty_test_test_info() {
    *CODE_GEN_TEST_RUN_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    319,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                319,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                319,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunEmptyTest>(TestFactoryImpl::<
                    CodeGenTestRunEmptyTest,
                >::new_code_gen_test_run_empty_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunEmptyTestVtable {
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
pub struct CodeGenTestRunInt32ConstantsTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunInt32ConstantsTest, base: CodeGenTest);

impl CodeGenTestRunInt32ConstantsTest {
    pub unsafe fn test_body(&self) {
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).int32_constant(i));
            check_eq!(i, m.call(), c"i == m.Call()");
        }
    }
}

pub static CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_int32_constants_test_test_info() {
    *CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunInt32Constants".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    325,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                325,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                325,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunInt32ConstantsTest>(
                    TestFactoryImpl::<CodeGenTestRunInt32ConstantsTest>::new_code_gen_test_run_int32_constants_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunInt32ConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_INT32_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGenTestRunInt32ConstantsTestVtable {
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
pub struct CodeGenTestRunSmiConstantsTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunSmiConstantsTest, base: CodeGenTest);

impl CodeGenTestRunSmiConstantsTest {
    pub unsafe fn test_body(&self) {
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {}
    }
}

pub static CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_smi_constants_test_test_info() {
    *CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunSmiConstants".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    333,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                333,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                333,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunSmiConstantsTest>(
                    TestFactoryImpl::<CodeGenTestRunSmiConstantsTest>::new_code_gen_test_run_smi_constants_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunSmiConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_SMI_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunSmiConstantsTestVtable {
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
pub struct CodeGenTestRunNumberConstantsTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunNumberConstantsTest, base: CodeGenTest);

impl CodeGenTestRunNumberConstantsTest {
    pub unsafe fn test_body(&self) {
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            self.run_number_constant(i);
        }
        let range_2 = ValueHelper::int32_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            self.run_number_constant(i as f64);
        }
        let mut i: i32 = 1;
        while i < Smi::MAX_VALUE && i != 0 {
            self.run_number_constant(i as f64);
            self.run_number_constant(negate_with_wraparound(i) as f64);
            self.run_number_constant((i | 1) as f64);
            self.run_number_constant((i | 3) as f64);
            i = shl_with_wraparound_i32(i, 1);
        }
        self.run_number_constant(Smi::MAX_VALUE as f64);
        self.run_number_constant((Smi::MAX_VALUE - 1) as f64);
        self.run_number_constant(Smi::MIN_VALUE as f64);
        self.run_number_constant((Smi::MIN_VALUE + 1) as f64);
    }
}

pub static CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_number_constants_test_test_info() {
    *CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunNumberConstants".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    351,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                351,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                351,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunNumberConstantsTest>(
                    TestFactoryImpl::<CodeGenTestRunNumberConstantsTest>::new_code_gen_test_run_number_constants_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunNumberConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_NUMBER_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGenTestRunNumberConstantsTestVtable {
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
pub struct CodeGenTestRunEmptyStringTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunEmptyStringTest, base: CodeGenTest);

impl CodeGenTestRunEmptyStringTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<TaggedObject>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler)
            .return_(rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler).string_constant(c"empty".p()));
        m.check_string(c"empty".p(), m.call_object());
    }
}

pub static CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_empty_string_test_test_info() {
    *CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunEmptyString".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    368,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                368,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                368,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunEmptyStringTest>(
                    TestFactoryImpl::<CodeGenTestRunEmptyStringTest>::new_code_gen_test_run_empty_string_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunEmptyStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_EMPTY_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunEmptyStringTestVtable {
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
pub struct CodeGenTestRunHeapConstantTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunHeapConstantTest, base: CodeGenTest);

impl CodeGenTestRunHeapConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<TaggedObject>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler)
            .return_(rt::base_after!(m, CallHelper<TaggedObject>, RawMachineAssembler).string_constant(c"empty".p()));
        m.check_string(c"empty".p(), m.call_object());
    }
}

pub static CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_heap_constant_test_test_info() {
    *CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunHeapConstant".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    374,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                374,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                374,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunHeapConstantTest>(
                    TestFactoryImpl::<CodeGenTestRunHeapConstantTest>::new_code_gen_test_run_heap_constant_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunHeapConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_HEAP_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunHeapConstantTestVtable {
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
pub struct CodeGenTestRunHeapNumberConstantTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunHeapNumberConstantTest, base: CodeGenTest);

impl CodeGenTestRunHeapNumberConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<Ptr<rt::c_void>>::construct(TestWithIsolate::i_isolate(self), self.zone())
        );
        let number = Handle_2::<HeapObject>::from_handle(
            rt::base_after!(m, CallHelper<Ptr<rt::c_void>>, RawMachineAssembler)
                .isolate()
                .factory()
                .new_heap_number_young(100.5),
        );
        rt::base_after!(m, CallHelper<Ptr<rt::c_void>>, RawMachineAssembler)
            .return_(rt::base_after!(m, CallHelper<Ptr<rt::c_void>>, RawMachineAssembler).heap_constant(number));
        let result =
            cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(m.call_3().raw() as usize));
        let _cmp = cmp_eq_impl_heap_object_heap_object(result, number.deref_heap_object());
        rt::check!(_cmp, v8_fatal, c"result == *number");
    }
}

pub static CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_heap_number_constant_test_test_info() {
    *CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunHeapNumberConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 380)).0), get_type_id_code_gen_test(), SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".p(), 380), SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".p(), 380), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunHeapNumberConstantTest>(TestFactoryImpl::<CodeGenTestRunHeapNumberConstantTest>::new_code_gen_test_run_heap_number_constant_test())).0).release().cast())
    };
}

impl CodeGenTestRunHeapNumberConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GEN_TEST_RUN_HEAP_NUMBER_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGenTestRunHeapNumberConstantTestVtable {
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
pub struct CodeGenTestRunParam1Test {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunParam1Test, base: CodeGenTest);

impl CodeGenTestRunParam1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int32()
            )
        );
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
            .return_(rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0));
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let result = m.call_with_arg(i);
            check_eq!(i, result, c"i == result");
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param1_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunParam1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    389,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                389,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                389,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunParam1Test>(TestFactoryImpl::<
                    CodeGenTestRunParam1Test,
                >::new_code_gen_test_run_param1_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunParam1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_PARAM1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunParam1TestVtable {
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
pub struct CodeGenTestRunParam2_1Test {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunParam2_1Test, base: CodeGenTest);

impl CodeGenTestRunParam2_1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        let p0 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0);
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(1);
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(p0);
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let result = m.call_with_2_args::<i32, i32>(i, -9999);
            check_eq!(i, result, c"i == result");
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM2_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param2_1_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM2_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunParam2_1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    400,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                400,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                400,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunParam2_1Test>(
                    TestFactoryImpl::<CodeGenTestRunParam2_1Test>::new_code_gen_test_run_param2_1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunParam2_1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_PARAM2_1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunParam2_1TestVtable {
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
pub struct CodeGenTestRunParam2_2Test {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunParam2_2Test, base: CodeGenTest);

impl CodeGenTestRunParam2_2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(
            m = RawMachineAssemblerTester::<i32>::construct_with_2_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int32(),
                MachineType::Int32()
            )
        );
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0);
        let p1 = rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(1);
        rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).return_(p1);
        let range = ValueHelper::int32_vector();
        for i in rt::values(range.begin(), range.end()) {
            let result = m.call_with_2_args::<i32, i32>(-7777, i);
            check_eq!(i, result, c"i == result");
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM2_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param2_2_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM2_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunParam2_2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    414,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                414,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                414,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunParam2_2Test>(
                    TestFactoryImpl::<CodeGenTestRunParam2_2Test>::new_code_gen_test_run_param2_2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunParam2_2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_PARAM2_2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunParam2_2TestVtable {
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
pub struct CodeGenTestRunParam3Test {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunParam3Test, base: CodeGenTest);

impl CodeGenTestRunParam3Test {
    pub unsafe fn test_body(&self) {
        for i in 0..3i32 {
            rt::object!(
                m = RawMachineAssemblerTester::<i32>::construct_with_3_args(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int32(),
                    MachineType::Int32(),
                    MachineType::Int32()
                )
            );
            let mut nodes: [Ptr<Node>; 3] = [
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(0),
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(1),
                rt::base_after!(m, CallHelper<i32>, RawMachineAssembler).parameter(2),
            ];
            rt::base_after!(m, CallHelper<i32>, RawMachineAssembler)
                .return_(*nodes.p().cast::<Ptr<Node>>().offset(i as isize));
            let mut p: [i32; 3] = [-99, -77, -88];
            let range = ValueHelper::int32_vector();
            for j in rt::values(range.begin(), range.end()) {
                *p.p().cast::<i32>().offset(i as isize).m() = j;
                let result = m.call_with_3_args::<i32, i32, i32, i32, i32, i32>(p[0], p[1], p[2]);
                check_eq!(j, result, c"j == result");
            }
        }
    }
}

pub static CODE_GEN_TEST_RUN_PARAM3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_param3_test_test_info() {
    *CODE_GEN_TEST_RUN_PARAM3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunParam3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    428,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                428,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                428,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunParam3Test>(TestFactoryImpl::<
                    CodeGenTestRunParam3Test,
                >::new_code_gen_test_run_param3_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunParam3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_PARAM3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunParam3TestVtable {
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
pub struct CodeGenTestRunBinopTesterTest {
    pub base: CodeGenTest,
}

rt::derives!(CodeGenTestRunBinopTesterTest, base: CodeGenTest);

impl CodeGenTestRunBinopTesterTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            rt::local!(bt = Int32BinopTester::construct(m));
            bt.add_return(bt.param0);
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_eq!(i, bt.call(i, 777), c"i == bt.call(i, 777)");
            }
        }
        {
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            rt::local!(bt = Int32BinopTester::construct(m));
            bt.add_return(bt.param1);
            let range = ValueHelper::int32_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_eq!(i, bt.call(666, i), c"i == bt.call(666, i)");
            }
        }
        {
            rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
            rt::local!(bt = Float64BinopTester::construct(m));
            bt.add_return(bt.param0);
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_double_eq!(i, bt.call(i, 9.0), c"DoubleWrapper(i) == DoubleWrapper(bt.call(i, 9.0))");
            }
        }
        rt::object!(m = RawMachineAssemblerTester::<i32>::construct(TestWithIsolate::i_isolate(self), self.zone()));
        rt::local!(bt = Float64BinopTester::construct(m));
        bt.add_return(bt.param1);
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_double_eq!(i, bt.call(-11.25, i), c"DoubleWrapper(i) == DoubleWrapper(bt.call(-11.25, i))");
        }
    }
}

pub static CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_binop_tester_test_test_info() {
    *CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RunBinopTester".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    445,
                ))
                .0,
            ),
            get_type_id_code_gen_test(),
            SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                445,
            ),
            SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/codegen-unittest.cc".p(),
                445,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunBinopTesterTest>(
                    TestFactoryImpl::<CodeGenTestRunBinopTesterTest>::new_code_gen_test_run_binop_tester_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeGenTestRunBinopTesterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_GEN_TEST_RUN_BINOP_TESTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: CodeGenTestRunBinopTesterTestVtable {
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

rt::derives!(CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest, base: CodeGenTest);

impl CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct(
                    TestWithIsolate::i_isolate(self),
                    self.zone()
                )
            );
            m.return_isize(m.base_raw_machine_assembler.int64_constant(0x12500000000));
            check_eq!(0x12500000000, m.call_isize(), c"0x12500000000 == m.Call()");
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<f64>::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Float64()
                )
            );
            m.return_f64(m.parameter(0));
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                check_double_eq!(i, m.call(i), c"DoubleWrapper(i) == DoubleWrapper(m.Call(i))");
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_with_2_args(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            m.return_isize(m.base_raw_machine_assembler.int64_add(m.parameter(0), m.parameter(1)));
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    check_eq!(
                        add_with_wraparound_isize(i, j),
                        m.call_isize_2(i, j),
                        c"base::AddWithWraparound(i, j) == m.Call(i, j)"
                    );
                    check_eq!(
                        add_with_wraparound_isize(j, i),
                        m.call_isize_2(j, i),
                        c"base::AddWithWraparound(j, i) == m.Call(j, i)"
                    );
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_with_3_args(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            m.return_isize(
                m.base_raw_machine_assembler
                    .int64_add(m.base_raw_machine_assembler.int64_add(m.parameter(0), m.parameter(1)), m.parameter(2)),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    check_eq!(add3(i, i, j), m.call_3(i, i, j), c"Add3(i, i, j) == m.Call(i, i, j)");
                    check_eq!(add3(i, j, i), m.call_3(i, j, i), c"Add3(i, j, i) == m.Call(i, j, i)");
                    check_eq!(add3(j, i, i), m.call_3(j, i, i), c"Add3(j, i, i) == m.Call(j, i, i)");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTester::<isize>::construct_with_4_args(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            m.return_isize(
                m.base_raw_machine_assembler.int64_add(
                    m.base_raw_machine_assembler.int64_add(
                        m.base_raw_machine_assembler.int64_add(m.parameter(0), m.parameter(1)),
                        m.parameter(2),
                    ),
                    m.parameter(3),
                ),
            );
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    check_eq!(
                        add4(i, i, i, j),
                        m.call_isize_isize(i, i, i, j),
                        c"Add4(i, i, i, j) == m.Call(i, i, i, j)"
                    );
                    check_eq!(
                        add4(i, i, j, i),
                        m.call_isize_isize(i, i, j, i),
                        c"Add4(i, i, j, i) == m.Call(i, i, j, i)"
                    );
                    check_eq!(
                        add4(i, j, i, i),
                        m.call_isize_isize(i, j, i, i),
                        c"Add4(i, j, i, i) == m.Call(i, j, i, i)"
                    );
                    check_eq!(
                        add4(j, i, i, i),
                        m.call_isize_isize(j, i, i, i),
                        c"Add4(j, i, i, i) == m.Call(j, i, i, i)"
                    );
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct(TestWithIsolate::i_isolate(self), self.zone())
            );
            let mut result: isize = 0;
            m.base_raw_machine_assembler.store(
                machine_type_for_c_isize().representation(),
                m.base_raw_machine_assembler.pointer_constant(result.p().cast()),
                m.base_raw_machine_assembler.int64_constant(0x12500000000),
                WriteBarrierKind::NoWriteBarrier,
            );
            m.base_raw_machine_assembler.return_(m.base_raw_machine_assembler.int32_constant(0));
            m.call_void();
            check_eq!(0x12500000000, result, c"0x12500000000 == result");
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_with_arg(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Float64()
                )
            );
            let mut result = 0.0f64;
            m.base_raw_machine_assembler.store(
                machine_type_for_c_f64().representation(),
                m.base_raw_machine_assembler.pointer_constant(result.p().cast()),
                m.parameter(0),
                WriteBarrierKind::NoWriteBarrier,
            );
            m.base_raw_machine_assembler.return_(m.base_raw_machine_assembler.int32_constant(0));
            let range = ValueHelper::float64_vector();
            for i in rt::values(range.begin(), range.end()) {
                m.call_f64(i);
                check_double_eq!(i, result, c"DoubleWrapper(i) == DoubleWrapper(result)");
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_with_2_args(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            let mut result: isize = 0;
            m.base_raw_machine_assembler.store(
                machine_type_for_c_isize().representation(),
                m.base_raw_machine_assembler.pointer_constant(result.p().cast()),
                m.base_raw_machine_assembler.int64_add(m.parameter(0), m.parameter(1)),
                WriteBarrierKind::NoWriteBarrier,
            );
            m.base_raw_machine_assembler.return_(m.base_raw_machine_assembler.int32_constant(0));
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    m.call_with_2_args(i, j);
                    check_eq!(add_with_wraparound_isize(i, j), result, c"base::AddWithWraparound(i, j) == result");
                    m.call_with_2_args(j, i);
                    check_eq!(add_with_wraparound_isize(j, i), result, c"base::AddWithWraparound(j, i) == result");
                }
            }
        }
        {
            rt::object!(
                m = BufferedRawMachineAssemblerTesterVoid::construct_with_3_args(
                    TestWithIsolate::i_isolate(self),
                    self.zone(),
                    MachineType::Int64(),
                    MachineType::Int64(),
                    MachineType::Int64()
                )
            );
            let mut result: isize = 0;
            m.base_raw_machine_assembler.store(
                machine_type_for_c_isize().representation(),
                m.base_raw_machine_assembler.pointer_constant(result.p().cast()),
                m.base_raw_machine_assembler
                    .int64_add(m.base_raw_machine_assembler.int64_add(m.parameter(0), m.parameter(1)), m.parameter(2)),
                WriteBarrierKind::NoWriteBarrier,
            );
            m.base_raw_machine_assembler.return_(m.base_raw_machine_assembler.int32_constant(0));
            let range = ValueHelper::int64_vector();
            for i in rt::values(range.begin(), range.end()) {
                let range_2 = ValueHelper::int64_vector();
                for j in rt::values(range_2.begin(), range_2.end()) {
                    m.call_with_3_args(i, i, j);
                    check_eq!(add3(i, i, j), result, c"Add3(i, i, j) == result");
                    m.call_with_3_args(i, j, i);
                    check_eq!(add3(i, j, i), result, c"Add3(i, j, i) == result");
                    m.call_with_3_args(j, i, i);
                    check_eq!(add3(j, i, i), result, c"Add3(j, i, i) == result");
                }
            }
        }
        rt::object!(
            m = BufferedRawMachineAssemblerTesterVoid::construct_with_4_args(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64(),
                MachineType::Int64()
            )
        );
        let mut result: isize = 0;
        m.base_raw_machine_assembler.store(
            machine_type_for_c_isize().representation(),
            m.base_raw_machine_assembler.pointer_constant(result.p().cast()),
            m.base_raw_machine_assembler.int64_add(
                m.base_raw_machine_assembler
                    .int64_add(m.base_raw_machine_assembler.int64_add(m.parameter(0), m.parameter(1)), m.parameter(2)),
                m.parameter(3),
            ),
            WriteBarrierKind::NoWriteBarrier,
        );
        m.base_raw_machine_assembler.return_(m.base_raw_machine_assembler.int32_constant(0));
        let range = ValueHelper::int64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                m.call_with_4_args(i, i, i, j);
                check_eq!(add4(i, i, i, j), result, c"Add4(i, i, i, j) == result");
                m.call_with_4_args(i, i, j, i);
                check_eq!(add4(i, i, j, i), result, c"Add4(i, i, j, i) == result");
                m.call_with_4_args(i, j, i, i);
                check_eq!(add4(i, j, i, i), result, c"Add4(i, j, i, i) == result");
                m.call_with_4_args(j, i, i, i);
                check_eq!(add4(j, i, i, i), result, c"Add4(j, i, i, i) == result");
            }
        }
    }
}

pub static CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_gen_test_run_buffered_raw_machine_assembler_tester_tester_test_test_info() {
    *CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeGenTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunBufferedRawMachineAssemblerTesterTester".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/codegen-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 495)).0), get_type_id_code_gen_test(), SuiteApiResolver::<CodeGenTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".p(), 495), SuiteApiResolver::<CodeGenTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/codegen-unittest.cc".p(), 495), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest>(TestFactoryImpl::<CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest>::new_code_gen_test_run_buffered_raw_machine_assembler_tester_tester_test())).0).release().cast())
    };
}

impl CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeGenTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_GEN_TEST_RUN_BUFFERED_RAW_MACHINE_ASSEMBLER_TESTER_TESTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeGenTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeGenTestRunBufferedRawMachineAssemblerTesterTesterTestVtable {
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
