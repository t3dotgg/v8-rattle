// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-assembler-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32LargeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NaNTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32OneTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32SmallTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32LargeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32OneTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest,
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest,
    UniquePtrMaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::STACK_SAVED_SAVED_FP_SIZE;
use crate::src::codegen::x64::register_x64::{FP_RETURN_REGISTER0, NO_REG, RAX, RETURN_REGISTER0, Register, XMMRegister};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, SaveFPRegsMode};
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::simulator::GeneratedCode;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::factory::CodeBuilder;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_code_gen_state::MaglevCodeGenState;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_maglev_assembler_test, get_type_id_test_with_native_context_and_zone,
};
use crate::test_::unittests::maglev::maglev_test::MaglevTest;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithNativeContext, TestWithNativeContextAndZone, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest {
    pub base: MaglevTest,
    pub codegen_state: MaglevCodeGenState,
    pub as_: MaglevAssembler,
}

rt::derives!(MaglevAssemblerTest, base: MaglevTest);

impl MaglevAssemblerTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_VTABLE));
        self.as_.destroy();
        self.codegen_state.destroy();
        MaglevTest::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        MaglevTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_VTABLE));
        self.codegen_state.construct(Ptr::null(), Ptr::null(), Ptr::null(), 0);
        self.as_.construct(TestWithNativeContext::isolate(self), self.zone(), self.codegen_state.p());
    }

    #[inline]
    pub unsafe fn finalize_and_run(&self, pass: Ptr<Label>, fail: Ptr<Label>) -> Handle_2<Code> {
        self.as_.bind(pass);
        self.as_.ret();
        self.as_.bind(fail);
        let mut desc = CodeDesc::new();
        self.as_.get_code_isolate(TestWithNativeContext::isolate(self), desc.p());
        rt::local!(
            build = CodeBuilder::construct(TestWithNativeContext::isolate(self), desc.p(), CodeKind::FOR_TESTING)
        );
        let res = build.try_build().to_handle_checked();
        let mut fun = GeneratedCode::<unsafe fn() -> usize>::from_address_usize_isolate(
            TestWithNativeContext::isolate(self).raw(),
            res.instruction_start(),
        );
        GeneratedCode::<unsafe fn() -> usize>::call_usize(fun.p().raw());
        res
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTest),
    pub setup: unsafe fn(*mut MaglevAssemblerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_VTABLE: rt::Const<(rt::VTable<MaglevAssemblerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MaglevAssemblerTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32OneTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32OneTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32OneTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, 1);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32One".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 54), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32OneTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32OneTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_one_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32OneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32OneTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32OneTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32OneTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32OneTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32OneTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32OneTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32OneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32OneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32OneTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, 0);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32Zero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 66), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_zero_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, u32::MAX as f64);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, u32::MAX as i32);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32Large".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 78), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32LargeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_large_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32LargeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32LargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32LargeTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, u32::MAX as f64 + 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_too_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32TooLarge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 90), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_too_large_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, -1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_negative_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32Negative".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 101), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_negative_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, -0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_negative_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32NegativeZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 111), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_negative_zero_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest),
    pub setup: unsafe fn(
        *mut MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 1.1);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_uint32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_not_itegral_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToUint32NotItegral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 121)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 121), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 121), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_not_itegral_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest),
    pub setup: unsafe fn(
        *mut MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32OneTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32OneTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32OneTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, 1);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_one_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32One".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 131), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32OneTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32OneTest>::new_maglev_assembler_test_try_truncate_double_to_int32_one_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32OneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32OneTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32OneTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32OneTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32OneTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32OneTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32OneTest),
    pub setup: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32OneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32OneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32OneTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, -1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, -1);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_minus_one_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32MinusOne".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 143)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 143), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 143), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest>::new_maglev_assembler_test_try_truncate_double_to_int32_minus_one_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, 0);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32Zero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 155), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest>::new_maglev_assembler_test_try_truncate_double_to_int32_zero_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, i32::MAX as f64);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, i32::MAX);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32Large".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 167), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32LargeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_large_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32LargeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32LargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32LargeTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, i32::MIN as f64);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.cmp(RETURN_REGISTER0, i32::MIN);
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(can_convert.p(), cannot_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_small_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32Small".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 179)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 179), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 179), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32SmallTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest>::new_maglev_assembler_test_try_truncate_double_to_int32_small_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32SmallTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32SmallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32SmallTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, -0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_negative_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32NegativeZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 192), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest>::new_maglev_assembler_test_try_truncate_double_to_int32_negative_zero_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest),
    pub setup: unsafe fn(
        *mut MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 1.1);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_not_itegral_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32NotItegral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 202), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest>::new_maglev_assembler_test_try_truncate_double_to_int32_not_itegral_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, i32::MAX as f64 + 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_too_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32TooLarge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 212)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 212), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 212), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_too_large_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, i32::MIN as f64 - 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_too_small_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32TooSmall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 223)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 223), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 223), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest>::new_maglev_assembler_test_try_truncate_double_to_int32_too_small_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, 5e-324);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_denormal_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32Denormal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 234), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest>::new_maglev_assembler_test_try_truncate_double_to_int32_denormal_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest),
    pub setup:
        unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, -5e-324);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_denormal_negative_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32DenormalNegative".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 244), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_denormal_negative_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest),
    pub setup: unsafe fn(
        *mut MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, f64::NAN);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_nan_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32NaN".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 254)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 254), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NaNTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest>::new_maglev_assembler_test_try_truncate_double_to_int32_nan_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NaNTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest),
    pub setup: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32NaNTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32NaNTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32InfTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32InfTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, f64::INFINITY);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_inf_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32Inf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 264), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32InfTest>::new_maglev_assembler_test_try_truncate_double_to_int32_inf_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32InfTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfTest),
    pub setup: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32InfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32InfTestVtable {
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
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest {
    pub unsafe fn test_body(&self) {
        self.as_.code_entry();
        self.as_.move_xmm_register_xmm_register_f64(FP_RETURN_REGISTER0, -f64::INFINITY);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        self.as_.try_truncate_double_to_int32(RETURN_REGISTER0, FP_RETURN_REGISTER0, cannot_convert.p());
        self.as_.jmp(can_convert.p(), LabelDistance::Far);
        self.finalize_and_run(cannot_convert.p(), can_convert.p());
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_inf_negative_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryTruncateDoubleToInt32InfNegative".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 274)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 274), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 274), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest>(TestFactoryImpl::<MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_inf_negative_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest),
    pub setup: unsafe fn(
        *mut MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTestVtable {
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
pub struct MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest {
    pub base: MaglevAssemblerTest,
}

rt::derives!(MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest, base: MaglevAssemblerTest);

impl MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest {
    pub unsafe fn test_body(&self) {
        let align = SYSTEM_POINTER_SIZE;
        // GP push_all / pop_all for 1..4 registers.
        {
            let mut t = rt::room!([RegListBase<Register>; 4]);
            *t.p().cast::<RegListBase<Register>>().m() = RegListBase::<Register> { regs: 1, _of: PhantomData };
            *t.p().cast::<RegListBase<Register>>().add(1).m() = RegListBase::<Register> { regs: 3, _of: PhantomData };
            *t.p().cast::<RegListBase<Register>>().add(2).m() = RegListBase::<Register> { regs: 7, _of: PhantomData };
            *t.p().cast::<RegListBase<Register>>().add(3).m() = RegListBase::<Register> { regs: 15, _of: PhantomData };
            let range = initializer_list::<RegListBase<Register>>::of(t.p().raw());
            for regs in rt::values(range.begin(), range.end()) {
                expect_eq!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut (self.as_.push_all(regs) % align)),
                    i32,
                    i32,
                    c"0",
                    c"as.PushAll(regs) % kAlign",
                    c"../../test/unittests/maglev/maglev-assembler-unittest.cc",
                    466
                );
                expect_eq_2!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut (self.as_.pop_all(regs) % align)),
                    i32,
                    i32,
                    c"0",
                    c"as.PopAll(regs) % kAlign",
                    c"../../test/unittests/maglev/maglev-assembler-unittest.cc",
                    467
                );
            }
        }
        // FP push_all / pop_all for 1..3 double registers.
        {
            let mut t = rt::room!([RegListBase<XMMRegister>; 3]);
            *t.p().cast::<RegListBase<XMMRegister>>().m() = RegListBase::<XMMRegister> { regs: 1, _of: PhantomData };
            *t.p().cast::<RegListBase<XMMRegister>>().add(1).m() =
                RegListBase::<XMMRegister> { regs: 3, _of: PhantomData };
            *t.p().cast::<RegListBase<XMMRegister>>().add(2).m() =
                RegListBase::<XMMRegister> { regs: 7, _of: PhantomData };
            let range = initializer_list::<RegListBase<XMMRegister>>::of(t.p().raw());
            for regs in rt::values(range.begin(), range.end()) {
                expect_eq!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut (self.as_.push_all_xmm_register(regs, STACK_SAVED_SAVED_FP_SIZE) % align)),
                    i32,
                    i32,
                    c"0",
                    c"as.PushAll(regs) % kAlign",
                    c"../../test/unittests/maglev/maglev-assembler-unittest.cc",
                    473
                );
                expect_eq_2!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut (self.as_.pop_all_xmm_register(regs, STACK_SAVED_SAVED_FP_SIZE) % align)),
                    i32,
                    i32,
                    c"0",
                    c"as.PopAll(regs) % kAlign",
                    c"../../test/unittests/maglev/maglev-assembler-unittest.cc",
                    474
                );
            }
        }
        // Caller-saved stack size with and without an excluded GP register.
        let mut t = rt::room!([SaveFPRegsMode; 2]);
        *t.p().cast::<SaveFPRegsMode>().m() = SaveFPRegsMode::Ignore;
        *t.p().cast::<SaveFPRegsMode>().add(1).m() = SaveFPRegsMode::Save;
        let range = initializer_list::<SaveFPRegsMode>::of(t.p().raw());
        for fp_mode in rt::values(range.begin(), range.end()) {
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut (self.as_.required_stack_size_for_caller_saved(fp_mode, NO_REG) % align)),
                i32,
                i32,
                c"0",
                c"as.RequiredStackSizeForCallerSaved(fp_mode) % kAlign",
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc",
                480
            );
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut (self.as_.required_stack_size_for_caller_saved(fp_mode, RAX) % align)),
                i32,
                i32,
                c"0",
                c"as.RequiredStackSizeForCallerSaved(fp_mode, rax) % kAlign",
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc",
                481
            );
        }
    }
}

pub static MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_stack_alignment_saved_register_and_frame_sizes_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackAlignmentSavedRegisterAndFrameSizes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 458)).0), get_type_id_maglev_assembler_test(), SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 458), SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 458), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest>(TestFactoryImpl::<MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest>::new_maglev_assembler_test_stack_alignment_saved_register_and_frame_sizes_test())).0).release().cast())
    };
}

impl MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MaglevAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MaglevAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTestVtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest),
    pub set_up: unsafe fn(*mut MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest),
    pub tear_down: unsafe fn(*mut MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest),
    pub test_body: unsafe fn(*mut MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest),
    pub setup: unsafe fn(
        *mut MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTestVtable {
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
pub struct MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest, base: TestWithNativeContextAndZone);

impl MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest {
    pub unsafe fn test_body(&self) {
        // Zero-argument functions with varying numbers of locals and temporaries.
        let mut sources: [Ptr<i8>; 5] = [
            c"(() => {})()".p(),
            c"(() => { let a = 1; return a; })()".p(),
            c"(() => { let a = 1, b = 2; return a + b; })()".p(),
            c"(() => { let a = 1, b = 2, c = 3; return (a + b) * (b + c); })()".p(),
            c"(() => { let a = 1, b = 2, c = 3, d = 4; return (a + b) * (c + d); })()".p(),
        ];
        let context = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .get_current_context();
        for src in rt::values_in(sources.p()) {
            let script = Ptr::to(&mut Script::compile(
                context,
                Ptr::to(&mut String::new_from_utf8(
                    WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                    src,
                    NewStringType::Normal,
                    -1,
                ))
                .to_local_checked(),
                Ptr::null(),
            ))
            .to_local_checked();
            let top_level = Utils::open_handle_script(script.deref());
            let mut is_compiled_scope =
                top_level.shared().is_compiled_scope_isolate(TestWithNativeContext::isolate(self));
            JSFunction::ensure_feedback_vector(
                TestWithNativeContext::isolate(self),
                DirectHandle::from_handle(top_level),
                is_compiled_scope.p(),
            );
            rt::scoped!(unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>, info = MaglevCompilationInfo::make(TestWithNativeContext::isolate(self), top_level, BytecodeOffset::none()));
            {
                rt::object!(persistent_scope = PersistentHandlesScope::construct(TestWithNativeContext::isolate(self)));
                check!(
                    MaglevCompiler::compile(TestWithNativeContext::isolate(self).as_local_isolate(), info.get()),
                    c"MaglevCompiler::Compile(isolate()->AsLocalIsolate(), info.get())"
                );
                Ptr::to(&mut rt::scoped(persistent_scope.detach()).0);
            }
            let graph = info.code_generator().graph();
            (StandardFrameConstants::FIXED_SLOT_COUNT_FROM_FP as u32)
                .wrapping_add(graph.tagged_stack_slots())
                .wrapping_add(graph.untagged_stack_slots());
        }
    }
}

pub static MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_spill_slot_alignment_test_stack_alignment_spill_slots_test_test_info() {
    *MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MaglevSpillSlotAlignmentTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackAlignmentSpillSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 487), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/maglev-assembler-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest>(TestFactoryImpl::<MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest>::new_maglev_spill_slot_alignment_test_stack_alignment_spill_slots_test())).0).release().cast())
    };
}

impl MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTestVtable {
    pub destroy: unsafe fn(*mut MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest),
    pub delete: unsafe fn(*mut MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest),
    pub set_up: unsafe fn(*mut MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest),
    pub tear_down: unsafe fn(*mut MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest),
    pub test_body: unsafe fn(*mut MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest),
    pub setup:
        unsafe fn(*mut MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTestVtable {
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
