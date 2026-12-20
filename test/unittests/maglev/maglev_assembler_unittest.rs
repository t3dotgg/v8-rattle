// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-assembler-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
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
    UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest, UniquePtrMaglevCompilationInfo,
    UniquePtrMaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest, UniquePtrPersistentHandles, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilder;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::STACK_SAVED_SAVED_FP_SIZE;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{FP_RETURN_REGISTER0, NO_REG, RAX, RETURN_REGISTER0, Register, XMMRegister};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, SaveFPRegsMode};
use crate::src::execution::isolate;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::simulator::GeneratedCode_3;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::factory::CodeBuilder;
use crate::src::maglev::maglev_assembler::MaglevAssembler;
use crate::src::maglev::maglev_code_gen_state::MaglevCodeGenState;
use crate::src::maglev::maglev_code_generator::MaglevCodeGenerator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compiler::MaglevCompiler;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::utils::BytecodeOffset;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_maglev_assembler_test, get_type_id_test_with_native_context_and_zone,
};
use crate::test_::unittests::maglev::maglev_test::MaglevTest;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct MaglevAssemblerTest {
    pub base: MaglevTest,
    pub codegen_state: MaglevCodeGenState,
    pub as_: MaglevAssembler,
}

impl MaglevAssemblerTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MAGLEV_ASSEMBLER_TEST_VTABLE.0.0.slots as *const rt::Table;
        MaglevAssembler::destroy(&raw mut (*this).as_);
        MaglevCodeGenState::destroy(&raw mut (*this).codegen_state);
        MaglevTest::destroy(this as *mut MaglevTest);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevTest::construct(this as *mut MaglevTest);
        *(this as *mut *const rt::Table) = &raw const MAGLEV_ASSEMBLER_TEST_VTABLE.0.0.slots as *const rt::Table;
        MaglevCodeGenState::construct(
            &raw mut (*this).codegen_state,
            std::ptr::null_mut::<MaglevCompilationInfo>(),
            std::ptr::null_mut::<MaglevSafepointTableBuilder>(),
            std::ptr::null_mut::<SourcePositionTableBuilder>(),
            0,
        );
        MaglevAssembler::construct(
            &raw mut (*this).as_,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            &raw mut (*this).codegen_state,
        );
    }

    #[inline]
    pub unsafe fn finalize_and_run(this: *mut Self, pass: *mut Label, fail: *mut Label) -> Handle<Code> {
        Assembler::bind(&raw mut (*this).as_.base.base.base.base.base, pass);
        MacroAssembler::ret(&raw mut (*this).as_.base);
        Assembler::bind(&raw mut (*this).as_.base.base.base.base.base, fail);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(
            &raw mut (*this).as_.base.base.base.base.base,
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            &raw mut desc,
        );
        rt::local!(
            build = CodeBuilder::construct(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ),
                &raw const desc,
                CodeKind::FOR_TESTING
            )
        );
        let res = CodeBuilder::try_build(build).to_handle_checked();
        let mut fun = <GeneratedCode_3<usize>>::from_address(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            Code::instruction_start(res.arrow().arrow()),
        );
        <GeneratedCode_3<usize>>::call(&raw mut fun);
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
        type_info: std::ptr::null(),
        slots: MaglevAssemblerTestVtable {
            destroy: MaglevAssemblerTest::destroy,
            delete: |p0| unsafe {
                MaglevAssemblerTest::destroy(p0);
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
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32OneTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32OneTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, 1);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32OneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32OneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32OneTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToUint32OneTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32OneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ONE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32OneTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32OneTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32OneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32OneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, 0);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            u32::MAX as f64,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, u32::MAX as i32);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32LargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32Large".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32LargeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_large_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_LARGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32LargeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32LargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            u32::MAX as f64 + 1.0,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_too_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32TooLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_too_large_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_TOO_LARGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32TooLargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, -1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_negative_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32Negative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_negative_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, -0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_negative_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32NegativeZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest>::new_maglev_assembler_test_try_truncate_double_to_uint32_negative_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NEGATIVE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32NegativeZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 1.1);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_uint32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_uint32_not_itegral_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToUint32NotItegral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest>,
                >(TestFactoryImplVtable::<
                    MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest,
                >::new_maglev_assembler_test_try_truncate_double_to_uint32_not_itegral_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_UINT32_NOT_ITEGRAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToUint32NotItegralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32OneTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32OneTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, 1);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_one_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32OneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32One".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                131,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32OneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32OneTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32OneTest>::new_maglev_assembler_test_try_truncate_double_to_int32_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32OneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32OneTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32OneTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32OneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32OneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, -1.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, -1);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_minus_one_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32MinusOne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                143,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest>::new_maglev_assembler_test_try_truncate_double_to_int32_minus_one_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_MINUS_ONE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32MinusOneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, 0);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32Zero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest>::new_maglev_assembler_test_try_truncate_double_to_int32_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32ZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            i32::MAX as f64,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, i32::MAX);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32LargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32Large".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32LargeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_large_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_LARGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32LargeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32LargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            i32::MIN as f64,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        MacroAssembler::cmp(&raw mut (*this).base.as_.base, RETURN_REGISTER0, i32::MIN);
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut can_convert,
            &raw mut cannot_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_small_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32SmallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32Small".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                179,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32SmallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest>::new_maglev_assembler_test_try_truncate_double_to_int32_small_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_SMALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32SmallTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32SmallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, -0.0);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_negative_zero_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32NegativeZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest>,
                >(TestFactoryImplVtable::<
                    MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest,
                >::new_maglev_assembler_test_try_truncate_double_to_int32_negative_zero_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NEGATIVE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32NegativeZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 1.1);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_not_itegral_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32NotItegral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest>,
                >(TestFactoryImplVtable::<
                    MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest,
                >::new_maglev_assembler_test_try_truncate_double_to_int32_not_itegral_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NOT_ITEGRAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32NotItegralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            i32::MAX as f64 + 1.0,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_too_large_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32TooLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                212,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_too_large_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_LARGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32TooLargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            i32::MIN as f64 - 1.0,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_too_small_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32TooSmall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                223,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest>::new_maglev_assembler_test_try_truncate_double_to_int32_too_small_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_TOO_SMALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32TooSmallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, 5e-324);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_denormal_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32Denormal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest>::new_maglev_assembler_test_try_truncate_double_to_int32_denormal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, -5e-324);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_denormal_negative_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32DenormalNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest>::new_maglev_assembler_test_try_truncate_double_to_int32_denormal_negative_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_DENORMAL_NEGATIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32DenormalNegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(&raw mut (*this).base.as_, FP_RETURN_REGISTER0, f64::NAN);
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_nan_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NaNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32NaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                254,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32NaNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest>::new_maglev_assembler_test_try_truncate_double_to_int32_nan_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_NAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32NaNTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32NaNTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32InfTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            f64::INFINITY,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_inf_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32Inf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                264,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32InfTest>>(TestFactoryImplVtable::<MaglevAssemblerTestTryTruncateDoubleToInt32InfTest>::new_maglev_assembler_test_try_truncate_double_to_int32_inf_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32InfTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32InfTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32InfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32InfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest {
    pub unsafe fn test_body(this: *mut Self) {
        MacroAssembler::code_entry(&raw mut (*this).base.as_.base);
        MaglevAssembler::move_xmm_register_xmm_register_f64(
            &raw mut (*this).base.as_,
            FP_RETURN_REGISTER0,
            -f64::INFINITY,
        );
        let mut can_convert = Label::new();
        let mut cannot_convert = Label::new();
        MaglevAssembler::try_truncate_double_to_int32(
            &raw mut (*this).base.as_,
            RETURN_REGISTER0,
            FP_RETURN_REGISTER0,
            &raw mut cannot_convert,
        );
        Assembler::jmp(&raw mut (*this).base.as_.base.base.base.base.base, &raw mut can_convert, LabelDistance::Far);
        MaglevAssemblerTest::finalize_and_run(
            this as *mut MaglevAssemblerTest,
            &raw mut cannot_convert,
            &raw mut can_convert,
        );
    }
}

pub static MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_try_truncate_double_to_int32_inf_negative_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryTruncateDoubleToInt32InfNegative".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrMaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest>,
                >(TestFactoryImplVtable::<
                    MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest,
                >::new_maglev_assembler_test_try_truncate_double_to_int32_inf_negative_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_TRY_TRUNCATE_DOUBLE_TO_INT32_INF_NEGATIVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTestVtable {
        destroy: MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestTryTruncateDoubleToInt32InfNegativeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest {
    pub base: MaglevAssemblerTest,
}

impl MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let align = SYSTEM_POINTER_SIZE;
        // GP push_all / pop_all for 1..4 registers.
        {
            let mut t = rt::room!([RegListBase<Register>; 4]);
            *(&raw mut t as *mut RegListBase<Register>) =
                RegListBase::<Register> { regs: 1, _of: std::marker::PhantomData };
            *(&raw mut t as *mut RegListBase<Register>).add(1) =
                RegListBase::<Register> { regs: 3, _of: std::marker::PhantomData };
            *(&raw mut t as *mut RegListBase<Register>).add(2) =
                RegListBase::<Register> { regs: 7, _of: std::marker::PhantomData };
            *(&raw mut t as *mut RegListBase<Register>).add(3) =
                RegListBase::<Register> { regs: 15, _of: std::marker::PhantomData };
            let range = initializer_list::<RegListBase<Register>> {
                __begin: &raw mut t as *const RegListBase<Register>,
                __size: 4,
            };
            for regs in rt::values(range.begin(), range.end()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PushAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::push_all(&raw mut (*this).base.as_.base, regs) % align),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                466,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PopAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::pop_all(&raw mut (*this).base.as_.base, regs) % align),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                467,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // FP push_all / pop_all for 1..3 double registers.
        {
            let mut t = rt::room!([RegListBase<XMMRegister>; 3]);
            *(&raw mut t as *mut RegListBase<XMMRegister>) =
                RegListBase::<XMMRegister> { regs: 1, _of: std::marker::PhantomData };
            *(&raw mut t as *mut RegListBase<XMMRegister>).add(1) =
                RegListBase::<XMMRegister> { regs: 3, _of: std::marker::PhantomData };
            *(&raw mut t as *mut RegListBase<XMMRegister>).add(2) =
                RegListBase::<XMMRegister> { regs: 7, _of: std::marker::PhantomData };
            let range = initializer_list::<RegListBase<XMMRegister>> {
                __begin: &raw mut t as *const RegListBase<XMMRegister>,
                __size: 3,
            };
            for regs in rt::values(range.begin(), range.end()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PushAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::push_all_xmm_register(
                            &raw mut (*this).base.as_.base,
                            regs,
                            STACK_SAVED_SAVED_FP_SIZE,
                        ) % align),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                473,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.PopAll(regs) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::pop_all_xmm_register(
                            &raw mut (*this).base.as_.base,
                            regs,
                            STACK_SAVED_SAVED_FP_SIZE,
                        ) % align),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                474,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // Caller-saved stack size with and without an excluded GP register.
        {
            let mut t = rt::room!([SaveFPRegsMode; 2]);
            *(&raw mut t as *mut SaveFPRegsMode) = SaveFPRegsMode::Ignore;
            *(&raw mut t as *mut SaveFPRegsMode).add(1) = SaveFPRegsMode::Save;
            let range = initializer_list::<SaveFPRegsMode> { __begin: &raw mut t as *const SaveFPRegsMode, __size: 2 };
            for fp_mode in rt::values(range.begin(), range.end()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.RequiredStackSizeForCallerSaved(fp_mode) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::required_stack_size_for_caller_saved(
                            &raw const (*this).base.as_.base,
                            fp_mode,
                            NO_REG,
                        ) % align),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                480,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"as.RequiredStackSizeForCallerSaved(fp_mode, rax) % kAlign".as_ptr(),
                        &0,
                        &(MacroAssembler::required_stack_size_for_caller_saved(
                            &raw const (*this).base.as_.base,
                            fp_mode,
                            RAX,
                        ) % align),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                                481,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_maglev_assembler_test_stack_alignment_saved_register_and_frame_sizes_test_test_info() {
    *MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MaglevAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackAlignmentSavedRegisterAndFrameSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_maglev_assembler_test(),
            SuiteApiResolver::<MaglevAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<MaglevAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrMaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest>>(TestFactoryImplVtable::<MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest>::new_maglev_assembler_test_stack_alignment_saved_register_and_frame_sizes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MaglevAssemblerTest::construct(this as *mut MaglevAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_ASSEMBLER_TEST_STACK_ALIGNMENT_SAVED_REGISTER_AND_FRAME_SIZES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MaglevAssemblerTest::destroy(this as *mut MaglevAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTestVtable {
        destroy: MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest::destroy,
        delete: |p0| unsafe {
            MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevAssemblerTestStackAlignmentSavedRegisterAndFrameSizesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Zero-argument functions with varying numbers of locals and temporaries.
        let sources: [*const i8; 5] = [
            c"(() => {})()".as_ptr(),
            c"(() => { let a = 1; return a; })()".as_ptr(),
            c"(() => { let a = 1, b = 2; return a + b; })()".as_ptr(),
            c"(() => { let a = 1, b = 2, c = 3; return (a + b) * (b + c); })()".as_ptr(),
            c"(() => { let a = 1, b = 2, c = 3, d = 4; return (a + b) * (c + d); })()".as_ptr(),
        ];
        let context = Isolate::get_current_context(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        for src in rt::values_in(&raw const sources) {
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                context,
                MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    src,
                    NewStringType::Normal,
                    -1,
                )),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            let top_level = Utils::open_handle_script(Local::<Script>::deref(&raw const script));
            let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
                JSFunction::shared(top_level.arrow().arrow()).arrow(),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
            );
            JSFunction::ensure_feedback_vector(
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                DirectHandle::<JSFunction>::from_handle(top_level),
                &raw mut is_compiled_scope,
            );
            rt::scoped!(
                UniquePtrMaglevCompilationInfo,
                info = MaglevCompilationInfo::make(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ),
                    top_level,
                    BytecodeOffset::none()
                )
            );
            {
                rt::object!(
                    persistent_scope =
                        PersistentHandlesScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ))
                );
                check!(
                    MaglevCompiler::compile(
                        isolate::Isolate::as_local_isolate(WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        )),
                        info.get()
                    ),
                    c"MaglevCompiler::Compile(isolate()->AsLocalIsolate(), info.get())"
                );
                &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0 as *mut UniquePtrPersistentHandles;
            }
            let graph = MaglevCodeGenerator::graph(MaglevCompilationInfo::code_generator(info.arrow()));
            (StandardFrameConstants::FIXED_SLOT_COUNT_FROM_FP as u32)
                .wrapping_add(Graph::tagged_stack_slots(graph))
                .wrapping_add(Graph::untagged_stack_slots(graph));
        }
    }
}

pub static MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_maglev_spill_slot_alignment_test_stack_alignment_spill_slots_test_test_info() {
    *MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MaglevSpillSlotAlignmentTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"StackAlignmentSpillSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/maglev-assembler-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrMaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest>>(TestFactoryImplVtable::<MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest>::new_maglev_spill_slot_alignment_test_stack_alignment_spill_slots_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MAGLEV_SPILL_SLOT_ALIGNMENT_TEST_STACK_ALIGNMENT_SPILL_SLOTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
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
    type_info: std::ptr::null(),
    slots: MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTestVtable {
        destroy: MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest::destroy,
        delete: |p0| unsafe {
            MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MaglevSpillSlotAlignmentTestStackAlignmentSpillSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
