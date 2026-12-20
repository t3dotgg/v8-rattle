// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-assembler-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3201_93201, __Cr_unique_ptr_56db_456db, __Cr_unique_ptr_9964_c9964, make_unique_T_712,
    unique_ptr_01a2, unique_ptr_1397, unique_ptr_35ad, unique_ptr_3a00, unique_ptr_3a34, unique_ptr_56ef,
    unique_ptr_63ab, unique_ptr_64f4, unique_ptr_6570, unique_ptr_6ce9, unique_ptr_6e9d, unique_ptr_711e,
    unique_ptr_7ca0, unique_ptr_7d7e, unique_ptr_9e20, unique_ptr_PersistentHandles, unique_ptr_ac42, unique_ptr_b825,
    unique_ptr_bd12, unique_ptr_ca8f, unique_ptr_f05f,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::label::Label;
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilder;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::kStackSavedSavedFPSize;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, kFPReturnRegister0, kReturnRegister0, no_reg, rax};
use crate::src::common::globals::{SaveFPRegsMode, kSystemPointerSize, save_fp_regs_mode};
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_code_gen_state::MaglevCodeGenState;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MaglevAssemblerTest, GetTypeId_TestWithNativeContextAndZone,
};
use crate::test_::unittests::maglev::maglev_test::MaglevTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin,
    WithInternalIsolateMixin, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct MaglevAssemblerTest {
    pub base: MaglevTest,
    pub codegen_state: MaglevCodeGenState,
    pub as_: MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest),
    pub delete: unsafe fn(*mut MaglevAssemblerTest),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest),
    pub Setup: unsafe fn(*mut MaglevAssemblerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_VTABLE: rt::Const<(rt::VTable<MaglevAssemblerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevAssemblerTest_vtable {
            destroy: MaglevAssemblerTest::dtor,
            delete: |p0| unsafe {
                MaglevAssemblerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MaglevAssemblerTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MaglevAssemblerTest_VTABLE.0.0.slots as *const rt::Table;
        MaglevAssembler::dtor(&raw mut (*this).as_);
        MaglevCodeGenState::dtor(&raw mut (*this).codegen_state);
        MaglevTest::dtor(this as *mut MaglevTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevTest::ctor(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) = &raw const MaglevAssemblerTest_VTABLE.0.0.slots as *const rt::Table;
        MaglevCodeGenState::ctor(
            &raw mut (*this).codegen_state,
            std::ptr::null_mut::<MaglevCompilationInfo>(),
            std::ptr::null_mut::<MaglevSafepointTableBuilder>(),
            std::ptr::null_mut::<SourcePositionTableBuilder>(),
            0,
        );
        MaglevAssembler::ctor(
            &raw mut (*this).as_,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            &raw mut (*this).codegen_state,
        );
    }

    #[inline]
    pub unsafe fn FinalizeAndRun(this: *mut Self, pass: *mut Label, fail: *mut Label) -> Handle<Code> {
        Assembler::bind(&raw mut (*this).as_.base.base.base.base.base, pass);
        MacroAssembler::Ret(&raw mut (*this).as_.base);
        Assembler::bind(&raw mut (*this).as_.base.base.base.base.base, fail);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            &raw mut (*this).as_.base.base.base.base.base,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            &raw mut desc,
        );
        rt::local!(build, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(
            build,
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            &raw const desc,
            code_kind::FOR_TESTING,
        );
        let res = Factory_CodeBuilder::TryBuild(build).ToHandleChecked();
        let mut fun = <internal_GeneratedCode_f6563<usize>>::internal_FromAddress_Isolate_ptr_usize_42632(
            WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            ),
            Code::instruction_start(res.internal_op_arrow_const_e867b().op_arrow()),
        );
        <internal_GeneratedCode_f6563<usize>>::internal_Call_259a8(&raw mut fun);
        res
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, 1);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_bd12::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test>::internal_new_64c84(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, 0);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64f4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                66,
            ),
            unique_ptr_64f4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test>::internal_new_414a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, u32::MAX as f64);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, u32::MAX as i32);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32Large".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_35ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test>::internal_new_5130a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32Large_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, u32::MAX as f64 + 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a00);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32TooLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                90,
            ),
            unique_ptr_3a00::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test,
                >::internal_new_1a44c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32TooLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, -1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a34);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32Negative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_3a34::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test,
                >::internal_new_bcc62());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32Negative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, -0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32NegativeZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_6e9d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test,
                >::internal_new_6570c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32NegativeZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 1.1);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToUint32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b825);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToUint32NotItegral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_b825::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test,
                >::internal_new_8530b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToUint32NotItegral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test),
    pub Setup:
        unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, 1);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_ac42::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test>::internal_new_75b74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32One_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, -1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, -1);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6570);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32MinusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    143,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                143,
            ),
            unique_ptr_6570::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test,
                >::internal_new_c39d6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32MinusOne_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, 0);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_711e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_711e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test>::internal_new_7d55a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Zero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, i32::MAX as f64);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, i32::MAX);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32Large".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_56ef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test>::internal_new_3fac1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Large_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, i32::MIN as f64);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        MacroAssembler::Cmp(&raw mut (*this).base.as_.base, kReturnRegister0, i32::MIN);
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_56db_456db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32Small".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                179,
            ),
            __Cr_unique_ptr_56db_456db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test>::internal_new_cb441(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Small_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, -0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca8f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32NegativeZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_ca8f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test,
                >::internal_new_d7057());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32NegativeZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 1.1);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ca0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32NotItegral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                202,
            ),
            unique_ptr_7ca0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test,
                >::internal_new_0f2bc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32NotItegral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, i32::MAX as f64 + 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7d7e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32TooLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    212,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                212,
            ),
            unique_ptr_7d7e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test,
                >::internal_new_1194e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32TooLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, i32::MIN as f64 - 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32TooSmall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    223,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                223,
            ),
            unique_ptr_01a2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test,
                >::internal_new_0bf28());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32TooSmall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, 5e-324);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f05f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32Denormal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_f05f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test,
                >::internal_new_c4ee6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Denormal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, -5e-324);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1397);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32DenormalNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_1397::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test,
                >::internal_new_5dcd3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32DenormalNegative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test),
    pub Setup:
        unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, f64::NAN);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9964_c9964);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32NaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                254,
            ),
            __Cr_unique_ptr_9964_c9964::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test>::internal_new_34acf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32NaN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test),
    pub Setup:
        unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, f64::INFINITY);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ce9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32Inf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    264,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                264,
            ),
            unique_ptr_6ce9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test>>(
                    TestFactoryImpl::<MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test>::internal_new_69fe1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32Inf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_vtable {
        destroy: MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MacroAssembler::CodeEntry(&raw mut (*this).base.as_.base);
        MaglevAssembler::Move_XMMRegister_f64(&raw mut (*this).base.as_, kFPReturnRegister0, -f64::INFINITY);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::TryTruncateDoubleToInt32(
            &raw mut (*this).base.as_,
            kReturnRegister0,
            kFPReturnRegister0,
            &raw mut cannot_convert,
        );
        Assembler::jmp_Label_ptr(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, Label::kFar);
        MaglevAssemblerTest::FinalizeAndRun(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_test_info_() {
    *MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e20);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryTruncateDoubleToInt32InfNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_9e20::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test,
                >::internal_new_9692d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_TryTruncateDoubleToInt32InfNegative_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test {
    pub base: MaglevAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test),
    pub delete: unsafe fn(*mut MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test),
    pub SetUp: unsafe fn(*mut MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test),
    pub TearDown: unsafe fn(*mut MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test),
    pub TestBody: unsafe fn(*mut MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test),
    pub Setup: unsafe fn(
        *mut MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_vtable {
        destroy: MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test::dtor,
        delete: |p0| unsafe {
            MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevAssemblerTest::ctor(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kAlign = kSystemPointerSize;
        // GP PushAll / PopAll for 1..4 registers.
        {
            let mut t_1 = rt::room!([RegListBase<Register>; 4]);
            *(&raw mut t_1 as *mut RegListBase<Register>) =
                RegListBase::<Register> { regs_: 1, _of: std::marker::PhantomData };
            *(&raw mut t_1 as *mut RegListBase<Register>).add(1) =
                RegListBase::<Register> { regs_: 3, _of: std::marker::PhantomData };
            *(&raw mut t_1 as *mut RegListBase<Register>).add(2) =
                RegListBase::<Register> { regs_: 7, _of: std::marker::PhantomData };
            *(&raw mut t_1 as *mut RegListBase<Register>).add(3) =
                RegListBase::<Register> { regs_: 15, _of: std::marker::PhantomData };
            let range_1 = initializer_list::<RegListBase<Register>> {
                __begin_: &raw mut t_1 as *const RegListBase<Register>,
                __size_: 4,
            };
            for regs in rt::values(range_1.begin(), range_1.end()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PushAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::PushAll(&raw mut (*this).base.as_.base, regs) % kAlign),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                466,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PopAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::PopAll(&raw mut (*this).base.as_.base, regs) % kAlign),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                467,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
            }
        }
        // FP PushAll / PopAll for 1..3 double registers.
        {
            let mut t_8 = rt::room!([RegListBase<XMMRegister>; 3]);
            *(&raw mut t_8 as *mut RegListBase<XMMRegister>) =
                RegListBase::<XMMRegister> { regs_: 1, _of: std::marker::PhantomData };
            *(&raw mut t_8 as *mut RegListBase<XMMRegister>).add(1) =
                RegListBase::<XMMRegister> { regs_: 3, _of: std::marker::PhantomData };
            *(&raw mut t_8 as *mut RegListBase<XMMRegister>).add(2) =
                RegListBase::<XMMRegister> { regs_: 7, _of: std::marker::PhantomData };
            let range_2 = initializer_list::<RegListBase<XMMRegister>> {
                __begin_: &raw mut t_8 as *const RegListBase<XMMRegister>,
                __size_: 3,
            };
            for regs in rt::values(range_2.begin(), range_2.end()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PushAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::PushAll_RegListBase_XMMRegister(
                            &raw mut (*this).base.as_.base,
                            regs,
                            kStackSavedSavedFPSize,
                        ) % kAlign),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor(
                                t_11.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                473,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PopAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::PopAll_RegListBase_XMMRegister(
                            &raw mut (*this).base.as_.base,
                            regs,
                            kStackSavedSavedFPSize,
                        ) % kAlign),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                474,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_14.live(), a_13);
                        }
                    }
                }
            }
        }
        // Caller-saved stack size with and without an excluded GP register.
        {
            let mut t_15 = rt::room!([SaveFPRegsMode; 2]);
            *(&raw mut t_15 as *mut SaveFPRegsMode) = save_fp_regs_mode::kIgnore;
            *(&raw mut t_15 as *mut SaveFPRegsMode).add(1) = save_fp_regs_mode::kSave;
            let range_3 = initializer_list::<i32> { __begin_: &raw mut t_15 as *const SaveFPRegsMode, __size_: 2 };
            for fp_mode in rt::values(range_3.begin(), range_3.end()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.RequiredStackSizeForCallerSaved(fp_mode) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::RequiredStackSizeForCallerSaved(
                            &raw const (*this).base.as_.base,
                            fp_mode,
                            no_reg,
                        ) % kAlign),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor(
                                t_18.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                480,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.RequiredStackSizeForCallerSaved(fp_mode, rax) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::RequiredStackSizeForCallerSaved(
                            &raw const (*this).base.as_.base,
                            fp_mode,
                            rax,
                        ) % kAlign),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_19, Message);
                            rt::temp!(t_21, AssertHelper);
                            Message::ctor(t_19.p());
                            let a_20 = t_19.live() as *const Message;
                            AssertHelper::ctor(
                                t_21.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                481,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_21.live(), a_20);
                        }
                    }
                }
            }
        }
    }
}

pub static MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_test_info_() {
    *MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackAlignmentSavedRegisterAndFrameSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            GetTypeId_MaglevAssemblerTest(),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                458,
            ),
            unique_ptr_63ab::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test>,
                >(TestFactoryImpl::<
                    MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test,
                >::internal_new_72608());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTest_StackAlignmentSavedRegisterAndFrameSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevAssemblerTest::dtor(this as *mut MaglevAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test),
    pub delete: unsafe fn(*mut MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test),
    pub SetUp: unsafe fn(*mut MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test),
    pub TearDown: unsafe fn(*mut MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test),
    pub TestBody: unsafe fn(*mut MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test),
    pub Setup: unsafe fn(
        *mut MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_vtable {
        destroy: MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test::dtor,
        delete: |p0| unsafe {
            MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Zero-argument functions with varying numbers of locals and temporaries.
        let kSources: [*const i8; 5] = [
            c"(() => {})()".as_ptr(),
            c"(() => { let a = 1; return a; })()".as_ptr(),
            c"(() => { let a = 1, b = 2; return a + b; })()".as_ptr(),
            c"(() => { let a = 1, b = 2, c = 3; return (a + b) * (b + c); })()".as_ptr(),
            c"(() => { let a = 1, b = 2, c = 3, d = 4; return (a + b) * (c + d); })()".as_ptr(),
        ];
        let context = Isolate::GetCurrentContext(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        ));
        for src in rt::values_in(&raw const kSources) {
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                context,
                MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                    <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                        this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
                    ),
                    src,
                    new_string_type::kNormal,
                    -1,
                )),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            let top_level =
                Utils::v8_OpenHandle_Script_ptr_bool_5982f(Local::<Script>::op_deref(&raw const script), false);
            let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
                JSFunction::shared(top_level.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
            );
            JSFunction::EnsureFeedbackVector(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(top_level),
                &raw mut is_compiled_scope,
            );
            let mut info = MaglevCompilationInfo::New(
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                top_level,
                BytecodeOffset::None_(),
            );
            let _info = rt::guard(&raw mut info);
            {
                rt::local!(persistent_scope, PersistentHandlesScope);
                PersistentHandlesScope::ctor(
                    persistent_scope,
                    WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>),
                );
                let _persistent_scope = rt::guard(persistent_scope);
                rt::check!(
                    MaglevCompiler::Compile(
                        crate::src::execution::isolate::Isolate::AsLocalIsolate(WithInternalIsolateMixin::<
                            WithContextMixin<TestWithIsolate>,
                        >::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>
                        )),
                        info.get()
                    ),
                    V8_Fatal,
                    c"MaglevCompiler::Compile(isolate()->AsLocalIsolate(), info.get())"
                );
                &mut rt::scoped(PersistentHandlesScope::Detach(persistent_scope)).0
                    as *mut unique_ptr_PersistentHandles;
            }
            let graph = MaglevCodeGenerator::graph(MaglevCompilationInfo::code_generator(info.op_arrow()));
            (StandardFrameConstants::kFixedSlotCountFromFp as u32)
                .wrapping_add(Graph::tagged_stack_slots(graph))
                .wrapping_add(Graph::untagged_stack_slots(graph));
        }
    }
}

pub static MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_test_info_() {
    *MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3201_93201);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MaglevSpillSlotAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackAlignmentSpillSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                487,
            ),
            __Cr_unique_ptr_3201_93201::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test>,
                >(TestFactoryImpl::<
                    MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test,
                >::internal_new_2f7eb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevSpillSlotAlignmentTest_StackAlignmentSpillSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}
