// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-breakpoints-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Eq;
use crate::lib::array::{Array0_3, array};
use crate::lib::functional::function_6;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest,
    UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest,
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest, allocator, make_unique,
    shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::__empty;
use crate::lib::vector::{
    VectorBreakLocationAllocator, VectorBreakPoint, VectorBreakpointValues, VectorI32Allocator,
    VectorLocationAllocator, VectorWasmValueAllocator,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_gt_3, cmp_eq_impl_13, cmp_eq_impl_7, cmp_eq_impl_8, cmp_eq_impl_i32_usize,
    cmp_ne_impl_tagged, v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::vector::{ConstVector, vector_of_array_ref};
use crate::src::codegen::signature::Signature;
use crate::src::debug::debug_interface;
use crate::src::debug::debug::{Debug, StepAction};
use crate::src::debug::debug_interface::{BreakReason, DebugDelegate, ExceptionType, set_debug_delegate};
use crate::src::debug::interface_types::Location;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, StackFrame, WasmFrame, WasmFrameSummary};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts;
use crate::src::objects::debug_objects::BreakPoint;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, TypeIdForManaged};
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::wasm::value_type::{ValueType, WASM_F32, WASM_F64, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmScript};
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_F32_S_CONVERT_I32, EXPR_F64_CONST,
    EXPR_F64_DIV, EXPR_F64_S_CONVERT_I64, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_GE_U, EXPR_I32_SUB, EXPR_I64_CONST,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP, EXPR_NOP, EXPR_RETURN,
};
use crate::src::wasm::wasm_value::{Construct, WasmValue};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::wasm_macro_gen::to_byte_module_type_index;
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn translate_location(runner: *mut WasmRunnerBase, loc: *const Location) -> Location {
    // Convert locations from {func_index, offset_in_func} to
    // {0, offset_in_module}.
    let func_index = Location::get_line_number(loc);
    let func_offset =
        (*TestingModuleBuilder::get_function_at(WasmRunnerBase::builder(runner), func_index)).code.offset() as i32;
    let offset = Location::get_column_number(loc).wrapping_add(func_offset);
    {
        rt::local!(v = Location::construct_with_line_number(0, offset));
        *v
    }
}

pub unsafe fn check_locations(
    runner: *mut WasmRunnerBase,
    native_module: *const NativeModule,
    start: Location,
    end: Location,
    expected_locations_init: initializer_list<Location>,
) {
    rt::scoped!(VectorBreakLocationAllocator, locations = VectorBreakLocationAllocator::new());
    rt::scoped!(VectorLocationAllocator, expected_locations = VectorLocationAllocator::new());
    for loc in rt::values(expected_locations_init.begin(), expected_locations_init.end()) {
        VectorLocationAllocator::push_back_move_move(
            &raw mut expected_locations,
            translate_location(runner, &raw const loc),
        );
    }
    let success = WasmScript::get_possible_breakpoints(
        native_module,
        &translate_location(runner, &raw const start),
        &translate_location(runner, &raw const end),
        &raw mut locations,
    );
    check!(success, c"success");
    rt::printf(
        c"got %d locations: ".as_ptr(),
        rt::va!(VectorBreakLocationAllocator::size(&raw const locations) as i32),
    );
    let mut i: usize = 0;
    let e = VectorBreakLocationAllocator::size(&raw const locations);
    while i != e {
        rt::printf(
            c"%s<%d,%d>".as_ptr(),
            rt::va!(
                if i == 0 { rt::EMPTY.as_ptr() } else { c", ".as_ptr() },
                Location::get_line_number(VectorBreakLocationAllocator::index(&raw mut locations, i) as *const Location),
                Location::get_column_number(
                    VectorBreakLocationAllocator::index(&raw mut locations, i) as *const Location
                )
            ),
        );
        i = i.wrapping_add(1);
    }
    rt::printf(c"\n".as_ptr(), rt::va!());
    check_eq_3!(
        VectorLocationAllocator::size(&raw const expected_locations),
        VectorBreakLocationAllocator::size(&raw const locations),
        c"expected_locations.size() == locations.size()"
    );
    let mut i: usize = 0;
    let e = VectorBreakLocationAllocator::size(&raw const locations);
    while i != e {
        check_eq!(
            Location::get_line_number(VectorLocationAllocator::index(&raw mut expected_locations, i)),
            Location::get_line_number(VectorBreakLocationAllocator::index(&raw mut locations, i) as *const Location),
            c"expected_locations[i].GetLineNumber() == locations[i].GetLineNumber()"
        );
        check_eq!(
            Location::get_column_number(VectorLocationAllocator::index(&raw mut expected_locations, i)),
            Location::get_column_number(VectorBreakLocationAllocator::index(&raw mut locations, i) as *const Location),
            c"expected_locations[i].GetColumnNumber() == locations[i].GetColumnNumber()"
        );
        i = i.wrapping_add(1);
    }
}

pub unsafe fn check_locations_fail(
    runner: *mut WasmRunnerBase,
    native_module: *const NativeModule,
    start: Location,
    end: Location,
) {
    rt::scoped!(VectorBreakLocationAllocator, locations = VectorBreakLocationAllocator::new());
    let success = WasmScript::get_possible_breakpoints(
        native_module,
        &translate_location(runner, &raw const start),
        &translate_location(runner, &raw const end),
        &raw mut locations,
    );
    check!(!success, c"!success");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler {
    pub base: DebugDelegate,
    pub isolate: *mut Isolate,
    pub count: i32,
    pub expected_breaks: VectorBreakPoint,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakHandlerAction {
    Continue = 3,
    StepOver = 1,
    StepInto,
    StepOut = 0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandlerBreakPoint {
    pub position: i32,
    pub action: BreakHandlerAction,
    pub pre_action: function_6,
}

impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn construct(this: *mut Self, position: i32, action: BreakHandlerAction) {
        (*this).position = position;
        (*this).action = action;
        function_6::construct::<BreakPointClosure>(&raw mut (*this).pre_action, BreakPointClosure { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPointClosure {
    pub _empty: u8,
}

impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn new(position: i32, action: BreakHandlerAction, pre_action: *mut function_6) -> Self {
        Self { position, action, pre_action: function_6::new_copy(pre_action) }
    }
}

impl rt::Destroy for BreakHandlerBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandlerBreakPoint) { BreakHandlerBreakPoint::destroy(this) }
}

impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            position: (*p1).position,
            action: (*p1).action,
            pre_action: function_6::new_copy(&raw const (*p1).pre_action),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { function_6::destroy(&raw mut (*this).pre_action); }
}

impl BreakHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        expected_breaks: initializer_list<BreakHandlerBreakPoint>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = &raw const BREAK_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).count = 0;
        VectorBreakPoint::construct_from_initializer_list_initializer_list_6(
            &raw mut (*this).expected_breaks,
            expected_breaks,
        );
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const BREAK_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        // Check that all expected breakpoints have been hit.
        let _cmp = cmp_eq_impl_i32_usize((*this).count, VectorBreakPoint::size(&raw const (*this).expected_breaks));
        rt::check!(_cmp, v8_fatal, c"count_ == expected_breaks_.size()");
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, std::ptr::null_mut::<DebugDelegate>());
        VectorBreakPoint::destroy_2(&raw mut (*this).expected_breaks);
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const VectorI32Allocator,
        break_reasons: EnumSet<BreakReason>,
    ) {
        rt::printf(c"Break #%d\n".as_ptr(), rt::va!((*this).count));
        check_gt_3!(
            VectorBreakPoint::size(&raw const (*this).expected_breaks),
            (*this).count,
            c"expected_breaks_.size() > count_"
        );
        // Check the current position.
        rt::local!(frame_it = DebuggableStackFrameIterator::construct((*this).isolate));
        let summ: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), DebuggableStackFrameIterator::frame(frame_it));
            *FrameSummary::as_wasm(t.live())
        };
        check_eq!(
            (*VectorBreakPoint::index(&raw mut (*this).expected_breaks, (*this).count as usize)).position,
            WasmFrameSummary::code_offset(&raw const summ),
            c"expected_breaks_[count_].position == summ.code_offset()"
        );
        function_6::call(
            &raw const (*VectorBreakPoint::index(&raw mut (*this).expected_breaks, (*this).count as usize)).pre_action,
        );
        let next_action = (*VectorBreakPoint::index(&raw mut (*this).expected_breaks, (*this).count as usize)).action;
        match next_action {
            BreakHandlerAction::Continue => {}
            BreakHandlerAction::StepOver | BreakHandlerAction::StepInto | BreakHandlerAction::StepOut => {
                Debug::prepare_step(Isolate::debug((*this).isolate), StepAction::step_action(next_action as i8));
            }
        }
        (*this).count = (*this).count.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandlerVtable {
    pub destroy: unsafe fn(*mut BreakHandler),
    pub delete: unsafe fn(*mut BreakHandler),
    pub script_compiled: unsafe fn(*mut BreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut BreakHandler, usize, *const VectorI32Allocator, u32),
    pub break_on_instrumentation: unsafe fn(*mut BreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut BreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut BreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut BreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for BreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandler) { BreakHandler::destroy(this) }
}

pub static BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<BreakHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BreakHandlerVtable {
        destroy: BreakHandler::destroy,
        delete: |p0| unsafe {
            BreakHandler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        script_compiled: |p0, p1, p2| unsafe {
            DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
        },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            BreakHandler::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            DebugDelegate::exception_thrown(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::exception_type(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_be_skipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            DebugDelegate::breakpoint_condition_evaluated(
                p0 as *mut DebugDelegate,
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

impl New<*const BreakHandlerBreakPoint, false, (), (), (), false> for BreakHandlerBreakPoint {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { BreakHandlerBreakPoint::new_copy(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BreakHandlerBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BreakHandlerBreakPoint::destroy(this) }
}

pub unsafe fn set_breakpoint(
    runner: *mut WasmRunnerBase,
    function_index: i32,
    byte_offset: i32,
    mut expected_set_byte_offset: i32,
) -> Handle<BreakPoint> {
    WasmRunnerBase::switch_to_debug(runner);
    let func_offset =
        (*TestingModuleBuilder::get_function_at(WasmRunnerBase::builder(runner), function_index)).code.offset() as i32;
    let mut code_offset = func_offset.wrapping_add(byte_offset);
    if expected_set_byte_offset == -1 {
        expected_set_byte_offset = byte_offset;
    }
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner));
    let script = DirectHandle::<Script>::with_object(
        WasmModuleObject::script(WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()),
        WasmRunnerBase::isolate(runner),
    );
    let break_point = Factory::new_break_point(
        Isolate::factory(WasmRunnerBase::isolate(runner)),
        {
            let v = *BREAK_INDEX.p();
            *BREAK_INDEX.p() = v.wrapping_add(1);
            v
        },
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(WasmRunnerBase::isolate(runner)) as *mut FactoryBase<Factory>,
        )),
    );
    check!(
        WasmScript::set_break_point(script, &raw mut code_offset, DirectHandle::<BreakPoint>::from_handle(break_point)),
        c"WasmScript::SetBreakPoint(script, &code_offset, break_point)"
    );
    break_point
}

pub static BREAK_INDEX: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn clear_breakpoint(
    runner: *mut WasmRunnerBase,
    function_index: i32,
    byte_offset: i32,
    break_point: DirectHandle<BreakPoint>,
) {
    let func_offset =
        (*TestingModuleBuilder::get_function_at(WasmRunnerBase::builder(runner), function_index)).code.offset() as i32;
    let code_offset = func_offset.wrapping_add(byte_offset);
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner));
    let script = DirectHandle::<Script>::with_object(
        WasmModuleObject::script(WasmInstanceObject::module_object(instance.arrow().arrow().arrow()).arrow()),
        WasmRunnerBase::isolate(runner),
    );
    check!(
        WasmScript::clear_break_point(script, code_offset, break_point),
        c"WasmScript::ClearBreakPoint(script, code_offset, break_point)"
    );
}

/// Wrapper with operator<<.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmValWrapper {
    pub val: WasmValue,
}

impl WasmValWrapper {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        WasmValue::eq(&raw const (*this).val, &raw const (*other).val)
    }
}

impl Eq<*const WasmValWrapper> for WasmValWrapper {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { WasmValWrapper::eq(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandler {
    pub base: DebugDelegate,
    pub isolate: *mut Isolate,
    pub count: i32,
    pub expected_values: VectorBreakpointValues,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakpointValues {
    pub locals: VectorWasmValueAllocator,
    pub stack: VectorWasmValueAllocator,
}

impl rt::Destroy for BreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakpointValues) { BreakpointValues::destroy(this) }
}

impl BreakpointValues {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorWasmValueAllocator::construct_copy(&raw mut (*this).locals, &raw const (*p1).locals);
        VectorWasmValueAllocator::construct_copy(&raw mut (*this).stack, &raw const (*p1).stack);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmValueAllocator::destroy(&raw mut (*this).stack);
        VectorWasmValueAllocator::destroy(&raw mut (*this).locals);
    }
}

impl CollectValuesBreakHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        expected_values: initializer_list<BreakpointValues>,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = &raw const COLLECT_VALUES_BREAK_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).count = 0;
        VectorBreakpointValues::construct_from_initializer_list_initializer_list(
            &raw mut (*this).expected_values,
            expected_values,
        );
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const COLLECT_VALUES_BREAK_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, std::ptr::null_mut::<DebugDelegate>());
        VectorBreakpointValues::destroy_2(&raw mut (*this).expected_values);
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const VectorI32Allocator,
        break_reasons: EnumSet<BreakReason>,
    ) {
        rt::printf(c"Break #%d\n".as_ptr(), rt::va!((*this).count));
        check_gt_3!(
            VectorBreakpointValues::size(&raw const (*this).expected_values),
            (*this).count,
            c"expected_values_.size() > count_"
        );
        let expected = VectorBreakpointValues::index(&raw mut (*this).expected_values, (*this).count as usize);
        (*this).count = (*this).count.wrapping_add(1);
        let _handles = rt::scoped(HandleScope::new((*this).isolate));
        rt::local!(frame_it = DebuggableStackFrameIterator::construct((*this).isolate));
        let frame = WasmFrame::cast(DebuggableStackFrameIterator::frame(frame_it) as *mut StackFrame);
        let debug_info = NativeModule::get_debug_info(WasmFrame::native_module(frame));
        let num_locals =
            DebugInfo::get_num_locals(debug_info, StackFrame::pc(frame as *const StackFrame), (*this).isolate);
        let _cmp =
            cmp_eq_impl_13::<usize, i32>(VectorWasmValueAllocator::size(&raw const (*expected).locals), num_locals);
        rt::check!(_cmp, v8_fatal, c"expected.locals.size() == num_locals");
        for i in 0..num_locals {
            let local_value = DebugInfo::get_local_value(
                debug_info,
                i,
                StackFrame::pc(frame as *const StackFrame),
                StackFrame::fp(frame as *const StackFrame),
                StackFrame::callee_fp(frame as *const StackFrame),
                (*this).isolate,
            );
            let _cmp = cmp_eq_impl_8::<WasmValWrapper, *const WasmValWrapper>(
                &WasmValWrapper { val: *VectorWasmValueAllocator::index(&raw mut (*expected).locals, i as usize) },
                &WasmValWrapper { val: local_value },
            );
            rt::check!(_cmp, v8_fatal, c"WasmValWrapper{expected.locals[i]} == WasmValWrapper{local_value}");
        }
        let stack_depth =
            DebugInfo::get_stack_depth(debug_info, StackFrame::pc(frame as *const StackFrame), (*this).isolate);
        let _cmp =
            cmp_eq_impl_13::<usize, i32>(VectorWasmValueAllocator::size(&raw const (*expected).stack), stack_depth);
        rt::check!(_cmp, v8_fatal, c"expected.stack.size() == stack_depth");
        for i in 0..stack_depth {
            let stack_value = DebugInfo::get_stack_value(
                debug_info,
                i,
                StackFrame::pc(frame as *const StackFrame),
                StackFrame::fp(frame as *const StackFrame),
                StackFrame::callee_fp(frame as *const StackFrame),
                (*this).isolate,
            );
            let _cmp = cmp_eq_impl_8::<WasmValWrapper, *const WasmValWrapper>(
                &WasmValWrapper { val: *VectorWasmValueAllocator::index(&raw mut (*expected).stack, i as usize) },
                &WasmValWrapper { val: stack_value },
            );
            rt::check!(_cmp, v8_fatal, c"WasmValWrapper{expected.stack[i]} == WasmValWrapper{stack_value}");
        }
        Debug::prepare_step(Isolate::debug((*this).isolate), StepAction::StepInto);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandlerVtable {
    pub destroy: unsafe fn(*mut CollectValuesBreakHandler),
    pub delete: unsafe fn(*mut CollectValuesBreakHandler),
    pub script_compiled: unsafe fn(*mut CollectValuesBreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut CollectValuesBreakHandler, usize, *const VectorI32Allocator, u32),
    pub break_on_instrumentation: unsafe fn(*mut CollectValuesBreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut CollectValuesBreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for CollectValuesBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectValuesBreakHandler) { CollectValuesBreakHandler::destroy(this) }
}

pub static COLLECT_VALUES_BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<CollectValuesBreakHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectValuesBreakHandlerVtable {
            destroy: CollectValuesBreakHandler::destroy,
            delete: |p0| unsafe {
                CollectValuesBreakHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            script_compiled: |p0, p1, p2| unsafe {
                DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                CollectValuesBreakHandler::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            break_on_instrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
            },
            exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::exception_thrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    ExceptionType::exception_type(p5),
                )
            },
            is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            should_be_skipped: |p0, p1, p2, p3| unsafe {
                DebugDelegate::should_be_skipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            should_enter_function: |p0, p1, p2, p3| unsafe {
                DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::breakpoint_condition_evaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

impl ConstructCopy<*const BreakpointValues, 0, (), (), (), (), (), (), (), (), (), (), 0> for BreakpointValues {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BreakpointValues::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BreakpointValues::destroy(this) }
}

/// Special template to explicitly cast to WasmValue.
pub unsafe fn make_wasm_val<Arg: Copy>(arg: Arg) -> WasmValue
where
    WasmValue: Construct<Arg>,
{
    rt::local!(WasmValue, v = <WasmValue as Construct<Arg>>::construct(arg));
    *v
}

/// Translate long to i64 (ambiguous otherwise).
pub unsafe fn make_wasm_val_isize(arg: isize) -> WasmValue {
    // NOLINT: allow long parameter
    rt::local!(v = WasmValue::construct_from_isize(arg));
    *v
}

pub unsafe fn wasm_vec_2(ret: *mut VectorWasmValueAllocator) {
    let mut arr = Array0_3::<WasmValue, 20> { __elems: [__empty { _empty: 0 }; 20], _of: std::marker::PhantomData };
    VectorWasmValueAllocator::construct_with_first_first::<__wrap_iter<*mut WasmValue>, *mut WasmValue>(
        ret,
        Array0_3::<WasmValue, 20>::begin(&raw mut arr),
        Array0_3::<WasmValue, 20>::end(&raw mut arr),
    );
}

pub unsafe fn wasm_vec_f64(ret: *mut VectorWasmValueAllocator, args: f64, args_2: f64) {
    let mut arr = array::<WasmValue, 2> { __elems: [make_wasm_val::<f64>(args), make_wasm_val::<f64>(args_2)] };
    VectorWasmValueAllocator::construct_with_first_first::<__wrap_iter<*mut WasmValue>, *mut WasmValue>(
        ret,
        array::<WasmValue, 2>::begin(&raw mut arr),
        array::<WasmValue, 2>::end(&raw mut arr),
    );
}

pub unsafe fn wasm_vec<Args0: Copy>(ret: *mut VectorWasmValueAllocator, args: Args0)
where
    WasmValue: Construct<Args0>,
{
    let mut arr = array::<WasmValue, 1> { __elems: [make_wasm_val::<Args0>(args)] };
    VectorWasmValueAllocator::construct_with_first_first::<__wrap_iter<*mut WasmValue>, *mut WasmValue>(
        ret,
        array::<WasmValue, 1>::begin(&raw mut arr),
        array::<WasmValue, 1>::end(&raw mut arr),
    );
}

pub unsafe fn wasm_vec_i32(ret: *mut VectorWasmValueAllocator, args: i32, args_2: isize, args_3: f32, args_4: f64) {
    let mut arr = array::<WasmValue, 4> {
        __elems: [
            make_wasm_val::<i32>(args),
            make_wasm_val_isize(args_2),
            make_wasm_val::<f32>(args_3),
            make_wasm_val::<f64>(args_4),
        ],
    };
    VectorWasmValueAllocator::construct_with_first_first::<__wrap_iter<*mut WasmValue>, *mut WasmValue>(
        ret,
        array::<WasmValue, 4>::begin(&raw mut arr),
        array::<WasmValue, 4>::end(&raw mut arr),
    );
}

pub unsafe fn wasm_vec_isize(ret: *mut VectorWasmValueAllocator, args: isize) {
    let mut arr = array::<WasmValue, 1> { __elems: [make_wasm_val_isize(args)] };
    VectorWasmValueAllocator::construct_with_first_first::<__wrap_iter<*mut WasmValue>, *mut WasmValue>(
        ret,
        array::<WasmValue, 1>::begin(&raw mut arr),
        array::<WasmValue, 1>::end(&raw mut arr),
    );
}

pub unsafe fn get_int_return_value(retval: MaybeDirectHandle<Object>) -> i32 {
    check!(!retval.is_null(), c"!retval.is_null()");
    let mut result: i32 = 0;
    check!(
        Object::to_int32_object(retval.to_handle_checked().deref_object(), &raw mut result),
        c"Object::ToInt32(*retval.ToHandleChecked(), &result)"
    );
    result
}

pub unsafe fn run_wasm_wasm_collect_possible_breakpoints(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let instance =
        TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner as *mut WasmRunnerBase)).deref();
    rt::scoped!(
        CppGCManagedPtr<NativeModule>,
        native_module = WasmModuleObject::native_module(WasmInstanceObject::module_object(instance.arrow()).arrow())
    );
    let _locations = rt::scoped(VectorLocationAllocator::new());
    // Check all locations for function 0.
    {
        rt::local!(t, [Location; 5]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 0));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 10));
                *v
            },
            initializer_list::<Location> {
                __begin: {
                    Location::construct_with_line_number(t as *mut Location, 0, 1);
                    Location::construct_with_line_number((t as *mut Location).add(1), 0, 2);
                    Location::construct_with_line_number((t as *mut Location).add(2), 0, 4);
                    Location::construct_with_line_number((t as *mut Location).add(3), 0, 6);
                    Location::construct_with_line_number((t as *mut Location).add(4), 0, 7);
                    t
                } as *const Location,
                __size: 5,
            },
        );
    }
    // Check a range ending at an instruction.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 2));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 4));
                *v
            },
            initializer_list::<Location> {
                __begin: {
                    Location::construct_with_line_number(&raw mut t as *mut Location, 0, 2);
                    &raw mut t
                } as *const Location,
                __size: 1,
            },
        );
    }
    // Check a range ending one behind an instruction.
    {
        let mut t = rt::room!([Location; 2]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 2));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 5));
                *v
            },
            initializer_list::<Location> {
                __begin: {
                    Location::construct_with_line_number(&raw mut t as *mut Location, 0, 2);
                    Location::construct_with_line_number((&raw mut t as *mut Location).add(1), 0, 4);
                    &raw mut t
                } as *const Location,
                __size: 2,
            },
        );
    }
    // Check a range starting at an instruction.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 7));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 8));
                *v
            },
            initializer_list::<Location> {
                __begin: {
                    Location::construct_with_line_number(&raw mut t as *mut Location, 0, 7);
                    &raw mut t
                } as *const Location,
                __size: 1,
            },
        );
    }
    // Check from an instruction to beginning of next function.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner as *mut WasmRunnerBase,
            CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
            {
                rt::local!(v = Location::construct_with_line_number(0, 7));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 10));
                *v
            },
            initializer_list::<Location> {
                __begin: {
                    Location::construct_with_line_number(&raw mut t as *mut Location, 0, 7);
                    &raw mut t
                } as *const Location,
                __size: 1,
            },
        );
    }
    // Check from end of one function (no valid instruction position) to beginning
    // of next function. Must be empty, but not fail.
    check_locations(
        runner as *mut WasmRunnerBase,
        CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
        {
            rt::local!(v = Location::construct_with_line_number(0, 8));
            *v
        },
        {
            rt::local!(v = Location::construct_with_line_number(0, 10));
            *v
        },
        initializer_list::<Location>::new(),
    );
    // Check from one after the end of the function. Must fail.
    check_locations_fail(
        runner as *mut WasmRunnerBase,
        CppGCManagedPtr::<NativeModule>::raw(&raw mut native_module),
        {
            rt::local!(v = Location::construct_with_line_number(0, 9));
            *v
        },
        {
            rt::local!(v = Location::construct_with_line_number(0, 10));
            *v
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_collect_possible_breakpoints(test_execution_tier::LIFTOFF);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmCollectPossibleBreakpoints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_collect_possible_breakpoints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_collect_possible_breakpoints(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_collect_possible_breakpoints_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmCollectPossibleBreakpoints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                282,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_collect_possible_breakpoints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_simple_break(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        4,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 4, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t.live() as *const BreakHandlerBreakPoint,
                __size: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_break(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_break_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmSimpleBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_break_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_break(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_break_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmSimpleBreak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_break_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_non_breakable_position(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((1024i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
            ] as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 4, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t.live() as *const BreakHandlerBreakPoint,
                __size: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(1024, get_int_return_value(retval), c"1024 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_non_breakable_position(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_non_breakable_position_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmNonBreakablePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_non_breakable_position_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_non_breakable_position(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_non_breakable_position_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmNonBreakablePosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    329,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                329,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_non_breakable_position_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_simple_stepping(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
            ] as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first i32_const.
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    // i32_const
    // i32_const
    // I32Add
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 3]);
        let a = t.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 1, BreakHandlerAction::StepOver);
        BreakHandlerBreakPoint::construct(a.add(1), 3, BreakHandlerAction::StepOver);
        BreakHandlerBreakPoint::construct(a.add(2), 5, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t.live() as *const BreakHandlerBreakPoint,
                __size: 3,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_stepping(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_stepping_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmSimpleStepping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_stepping_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_simple_stepping(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_stepping_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmSimpleStepping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                347,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_stepping_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_step_in_and_out(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner::<i32, i32>::construct(execution_tier));
    WasmRunnerBase::switch_to_debug(runner as *mut WasmRunnerBase);
    let f2 = WasmRunnerBase::new_function::<()>(runner as *mut WasmRunnerBase, std::ptr::null::<i8>());
    WasmFunctionCompiler::allocate_local(f2, WASM_I32.to_value_type());
    // Call f2 via indirect call, because a direct call requires f2 to exist when
    // we compile main, but we need to compile main first so that the order of
    // functions in the code section matches the function indexes.

    // return arg0
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_RETURN as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    // for (int i = 0; i < 10; ++i) { f2(i); }
    WasmFunctionCompiler::build(
        f2,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                10 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_GE_U as u8,
                EXPR_BR_IF as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SUB as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_CALL_FUNCTION as u8,
                WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as u8,
                EXPR_DROP as u8,
                EXPR_BR as u8,
                1u8,
                EXPR_END as u8,
            ] as *const [u8; 24] as *const u8,
            __size: 24,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmFunctionCompiler::function_index(f2),
    );
    // Set first breakpoint on the local_get (offset 19) before the Call.
    set_breakpoint(runner as *mut WasmRunnerBase, WasmFunctionCompiler::function_index(f2) as i32, 19, 19);
    // local_get
    // Call
    // in f2
    // After Call
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 4]);
        let a = t.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 19, BreakHandlerAction::StepInto);
        BreakHandlerBreakPoint::construct(a.add(1), 21, BreakHandlerAction::StepInto);
        BreakHandlerBreakPoint::construct(a.add(2), 1, BreakHandlerAction::StepOut);
        BreakHandlerBreakPoint::construct(a.add(3), 23, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t.live() as *const BreakHandlerBreakPoint,
                __size: 4,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    check!(
        !Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
            global,
            ConstVector::<DirectHandle<Object>>::new()
        )
        .base
        .is_null(),
        c"!Execution::Call(isolate, main_fun_wrapper, global, {}).is_null()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_step_in_and_out(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_step_in_and_out_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmStepInAndOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_step_in_and_out_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_step_in_and_out(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_step_in_and_out_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmStepInAndOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_step_in_and_out_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_get_locals_and_stack(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner::<(), i32>::construct(execution_tier));
    WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_I64.to_value_type());
    WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_F32.to_value_type());
    WasmRunnerBase::allocate_local(runner as *mut WasmRunnerBase, WASM_F64.to_value_type());
    // set [1] to 17
    // set [2] to <arg0> = 7
    // set [3] to <arg1>/2 = 8.5
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
                17 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_SET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_F32_S_CONVERT_I32 as u8,
                EXPR_LOCAL_SET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_F64_S_CONVERT_I64 as u8,
                EXPR_F64_CONST as u8,
                bit_cast::<f64, usize>(&2.0) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 8) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 16) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 24) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 32) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 40) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 48) as u8,
                (bit_cast::<f64, usize>(&2.0) >> 56) as u8,
                EXPR_F64_DIV as u8,
                EXPR_LOCAL_SET as u8,
                3u8,
            ] as *const [u8; 24] as *const u8,
            __size: 24,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first instruction (7 bytes for local decls: num
    // entries + 3x<count, type>).
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        7,
        7,
    );
    // params + locals          stack
    // 0: i64.const[17]
    // 1: set_local[1]
    // 2: get_local[0]
    // 3: f32.convert_s
    // 4: set_local[2]
    // 5: get_local[1]
    // 6: f64.convert_s
    // 7: f64.const[2]
    // 8: f64.div
    // 9: set_local[3]
    // 10: end
    rt::local!(break_handler, CollectValuesBreakHandler);
    {
        rt::temp!(t, [BreakpointValues; 11]);
        let a = t.p() as *mut BreakpointValues;
        wasm_vec_i32(&raw mut (*a).locals, 7, 0, 0.0, 0.0);
        wasm_vec_2(&raw mut (*a).stack);
        let v = a.add(1);
        wasm_vec_i32(&raw mut (*v).locals, 7, 0, 0.0, 0.0);
        wasm_vec_isize(&raw mut (*v).stack, 17);
        let v_2 = a.add(2);
        wasm_vec_i32(&raw mut (*v_2).locals, 7, 17, 0.0, 0.0);
        wasm_vec_2(&raw mut (*v_2).stack);
        let v_3 = a.add(3);
        wasm_vec_i32(&raw mut (*v_3).locals, 7, 17, 0.0, 0.0);
        wasm_vec::<i32>(&raw mut (*v_3).stack, 7);
        let v_4 = a.add(4);
        wasm_vec_i32(&raw mut (*v_4).locals, 7, 17, 0.0, 0.0);
        wasm_vec::<f32>(&raw mut (*v_4).stack, 7.0);
        let v_5 = a.add(5);
        wasm_vec_i32(&raw mut (*v_5).locals, 7, 17, 7.0, 0.0);
        wasm_vec_2(&raw mut (*v_5).stack);
        let v_6 = a.add(6);
        wasm_vec_i32(&raw mut (*v_6).locals, 7, 17, 7.0, 0.0);
        wasm_vec_isize(&raw mut (*v_6).stack, 17);
        let v_7 = a.add(7);
        wasm_vec_i32(&raw mut (*v_7).locals, 7, 17, 7.0, 0.0);
        wasm_vec::<f64>(&raw mut (*v_7).stack, 17.0);
        let v_8 = a.add(8);
        wasm_vec_i32(&raw mut (*v_8).locals, 7, 17, 7.0, 0.0);
        wasm_vec_f64(&raw mut (*v_8).stack, 17.0, 2.0);
        let v_9 = a.add(9);
        wasm_vec_i32(&raw mut (*v_9).locals, 7, 17, 7.0, 0.0);
        wasm_vec::<f64>(&raw mut (*v_9).stack, 8.5);
        let v_10 = a.add(10);
        wasm_vec_i32(&raw mut (*v_10).locals, 7, 17, 7.0, 8.5);
        wasm_vec_2(&raw mut (*v_10).stack);
        CollectValuesBreakHandler::construct(
            break_handler,
            isolate,
            initializer_list::<BreakpointValues> { __begin: t.live() as *const BreakpointValues, __size: 11 },
        );
    }
    let _break_handler = rt::guard(break_handler);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let mut args: [DirectHandle<Object>; 1] =
        [DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(7),
            isolate,
        ))];
    check!(
        !Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
            global,
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector()
        )
        .base
        .is_null(),
        c"!Execution::Call(isolate, main_fun_wrapper, global, base::VectorOf(args)) .is_null()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_get_locals_and_stack(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_get_locals_and_stack_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmGetLocalsAndStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest>,
                >(TestFactoryImplVtable::<
                    WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest,
                >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_get_locals_and_stack_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_get_locals_and_stack(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_get_locals_and_stack_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmGetLocalsAndStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                410,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_get_locals_and_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_remove_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                14 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut to_delete = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        4,
        4,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 3]);
        let a = t_2.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 1, BreakHandlerAction::Continue);
        function_6::construct::<RunWasmWasmRemoveBreakPointClosure>(
            t.p(),
            RunWasmWasmRemoveBreakPointClosure { runner, to_delete: &raw mut to_delete },
        );
        *a.add(1) = BreakHandlerBreakPoint::new(2, BreakHandlerAction::Continue, t.live());
        BreakHandlerBreakPoint::construct(a.add(2), 4, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t_2.live() as *const BreakHandlerBreakPoint,
                __size: 3,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_break_point(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmRemoveBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest>,
                >(TestFactoryImplVtable::<
                    WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest,
                >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_break_point_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_break_point(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmRemoveBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                457,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest>,
                >(TestFactoryImplVtable::<
                    WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest,
                >::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_break_point_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWasmRemoveBreakPointClosure {
    pub runner: *mut WasmRunner_2<i32>,
    pub to_delete: *mut Handle<BreakPoint>,
}

impl RunWasmWasmRemoveBreakPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::from_handle(*(*this).to_delete),
        );
    }
}

impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for RunWasmWasmRemoveBreakPointClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RunWasmWasmRemoveBreakPointClosure::call(this) }
}

pub unsafe fn run_wasm_wasm_remove_last_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                14 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut to_delete = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 2]);
        let a = t_2.p() as *mut BreakHandlerBreakPoint;
        BreakHandlerBreakPoint::construct(a, 1, BreakHandlerAction::Continue);
        function_6::construct::<RunWasmWasmRemoveLastBreakPointClosure>(
            t.p(),
            RunWasmWasmRemoveLastBreakPointClosure { runner, to_delete: &raw mut to_delete },
        );
        *a.add(1) = BreakHandlerBreakPoint::new(2, BreakHandlerAction::Continue, t.live());
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t_2.live() as *const BreakHandlerBreakPoint,
                __size: 2,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_last_break_point(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_last_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmRemoveLastBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_last_break_point_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_last_break_point(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_last_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmRemoveLastBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_last_break_point_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWasmRemoveLastBreakPointClosure {
    pub runner: *mut WasmRunner_2<i32>,
    pub to_delete: *mut Handle<BreakPoint>,
}

impl RunWasmWasmRemoveLastBreakPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::from_handle(*(*this).to_delete),
        );
    }
}

impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for RunWasmWasmRemoveLastBreakPointClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RunWasmWasmRemoveLastBreakPointClosure::call(this) }
}

pub unsafe fn run_wasm_wasm_remove_all_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                14 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    let mut bp1 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    let mut bp2 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        2,
        2,
    );
    let mut bp3 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 1]);
        function_6::construct::<RunWasmWasmRemoveAllBreakPointClosure>(
            t.p(),
            RunWasmWasmRemoveAllBreakPointClosure { runner, bp1: &raw mut bp1, bp2: &raw mut bp2, bp3: &raw mut bp3 },
        );
        *t_2.p() = [BreakHandlerBreakPoint::new(1, BreakHandlerAction::Continue, t.live())];
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t_2.live() as *const [BreakHandlerBreakPoint; 1] as *const BreakHandlerBreakPoint,
                __size: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_all_break_point(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_all_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmRemoveAllBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_all_break_point_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_remove_all_break_point(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_all_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmRemoveAllBreakPoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    516,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                516,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_all_break_point_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmWasmRemoveAllBreakPointClosure {
    pub runner: *mut WasmRunner_2<i32>,
    pub bp1: *mut Handle<BreakPoint>,
    pub bp2: *mut Handle<BreakPoint>,
    pub bp3: *mut Handle<BreakPoint>,
}

impl RunWasmWasmRemoveAllBreakPointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            1,
            DirectHandle::<BreakPoint>::from_handle(*(*this).bp1),
        );
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            3,
            DirectHandle::<BreakPoint>::from_handle(*(*this).bp3),
        );
        clear_breakpoint(
            (*this).runner as *mut WasmRunnerBase,
            WasmRunnerBase::function_index((*this).runner as *mut WasmRunnerBase) as i32,
            2,
            DirectHandle::<BreakPoint>::from_handle(*(*this).bp2),
        );
    }
}

impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for RunWasmWasmRemoveAllBreakPointClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { RunWasmWasmRemoveAllBreakPointClosure::call(this) }
}

pub unsafe fn run_wasm_wasm_break_in_post_mvp(execution_tier: TestExecutionTier) {
    // This test checks that we don't fail if experimental / post-MVP opcodes are
    // being used. There was a bug where we were trying to update the "detected"
    // features set, but we were passing a nullptr when compiling with
    // breakpoints.
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    // [] -> [i32, i32]
    let mut sig_types: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
    let sig = Signature::<ValueType>::new(2, 0, &raw mut sig_types as *const ValueType);
    let sig_idx =
        TestingModuleBuilder::add_signature(WasmRunnerBase::builder(runner as *mut WasmRunnerBase), &raw const sig);
    let return_: i32 = 13;
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                to_byte_module_type_index(sig_idx),
                EXPR_I32_CONST as u8,
                13 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                23 & (1u8 << 7).wrapping_sub(1),
                EXPR_END as u8,
                EXPR_DROP as u8,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 3, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t.live() as *const BreakHandlerBreakPoint,
                __size: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(return_, get_int_return_value(retval), c"kReturn == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_break_in_post_mvp(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_break_in_post_mvp_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmBreakInPostMVP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_break_in_post_mvp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_wasm_break_in_post_mvp(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_break_in_post_mvp_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmBreakInPostMVP".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_break_in_post_mvp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest),
    pub setup:
        unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_regress10889(execution_tier: TestExecutionTier) {
    rt::object!(scope_print_wasm_code = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).print_wasm_code, true));
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)] as *const [u8; 2] as *const u8,
            __size: 2,
        },
    );
    set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress10889(test_execution_tier::LIFTOFF); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_regress10889_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Regress10889".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffRegress10889Test>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffRegress10889Test>::new_wasm_breakpoints_test_run_wasm_liftoff_regress10889_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress10889(test_execution_tier::TURBOFAN); }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_regress10889_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Regress10889".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    578,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                578,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanRegress10889Test>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanRegress10889Test>::new_wasm_breakpoints_test_run_wasm_turbofan_regress10889_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test),
    pub setup: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffRegress10889Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffRegress10889Test::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffRegress10889Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffRegress10889Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test),
    pub setup: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanRegress10889Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanRegress10889Test::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanRegress10889Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanRegress10889Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_wasm_breakpoint_multiple_scripts(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_NOP as u8,
                EXPR_I32_CONST as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    WasmRunnerBase::switch_to_debug(runner as *mut WasmRunnerBase);
    let instance = TestingModuleBuilder::instance_object(WasmRunnerBase::builder(runner as *mut WasmRunnerBase));
    let module_object = DirectHandle::<WasmModuleObject>::with_object(
        WasmInstanceObject::module_object(instance.arrow().arrow().arrow()),
        isolate,
    );
    let script1 =
        DirectHandle::<Script>::with_object(WasmModuleObject::script(module_object.arrow().arrow().arrow()), isolate);
    rt::scoped!(
        shared_ptr<NativeModule>,
        native_module = CppGCManaged::<NativeModule>::get::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>(
            WasmModuleObject::managed_native_module(module_object.arrow().arrow().arrow()).arrow()
        )
    );
    let script2 = WasmEngine::get_or_create_script(
        get_wasm_engine(),
        isolate,
        &raw const native_module,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"custom://other-url.wasm".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
    );
    let _cmp = cmp_ne_impl_tagged::<Script>(script1.deref(), script2.deref());
    rt::check!(_cmp, v8_fatal, c"*script1 != *script2");
    let func_offset = (*TestingModuleBuilder::get_function_at(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
    ))
    .code
    .offset() as i32;
    let mut code_offset = func_offset.wrapping_add(1);
    let bp1 = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
        Isolate::factory(isolate),
        1,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    ));
    let bp2 = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
        Isolate::factory(isolate),
        2,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    ));
    let bp3 = DirectHandle::<BreakPoint>::from_handle(Factory::new_break_point(
        Isolate::factory(isolate),
        3,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    ));
    // Set two breakpoints at the same offset on script1, and one on script2.
    check!(
        WasmScript::set_break_point(script1, &raw mut code_offset, bp1),
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp1)"
    );
    check!(
        WasmScript::set_break_point(script1, &raw mut code_offset, bp2),
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp2)"
    );
    check!(
        WasmScript::set_break_point(script2, &raw mut code_offset, bp3),
        c"WasmScript::SetBreakPoint(script2, &code_offset, bp3)"
    );
    // Clearing bp1 (on script1) and bp3 (on script2) must leave bp2 active on
    // script1.
    check!(
        WasmScript::clear_break_point(script1, code_offset, bp1),
        c"WasmScript::ClearBreakPoint(script1, code_offset, bp1)"
    );
    check!(
        WasmScript::clear_break_point(script2, code_offset, bp3),
        c"WasmScript::ClearBreakPoint(script2, code_offset, bp3)"
    );
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        BreakHandlerBreakPoint::construct(t.p() as *mut BreakHandlerBreakPoint, 1, BreakHandlerAction::Continue);
        BreakHandler::construct(
            count_breaks,
            isolate,
            initializer_list::<BreakHandlerBreakPoint> {
                __begin: t.live() as *const BreakHandlerBreakPoint,
                __size: 1,
            },
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let mut retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
    // Clearing the last remaining breakpoint (bp2 on script1) must remove it
    // from DebugInfo, and clearing again must return false.
    check!(
        WasmScript::clear_break_point(script1, code_offset, bp2),
        c"WasmScript::ClearBreakPoint(script1, code_offset, bp2)"
    );
    check!(
        !WasmScript::clear_break_point(script1, code_offset, bp2),
        c"!WasmScript::ClearBreakPoint(script1, code_offset, bp2)"
    );
    retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_breakpoint_multiple_scripts(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_breakpoint_multiple_scripts_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmBreakpointMultipleScripts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_breakpoint_multiple_scripts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_breakpoint_multiple_scripts(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_breakpoint_multiple_scripts_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmBreakpointMultipleScripts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_breakpoint_multiple_scripts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandler {
    pub base: DebugDelegate,
    pub isolate: *mut Isolate,
    pub skipped_offset: i32,
    pub hit_offsets: *mut VectorI32Allocator,
    pub hit_breakpoint_ids: *mut VectorI32Allocator,
}

impl SkipListBreakHandler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        skipped_offset: i32,
        hit_offsets: *mut VectorI32Allocator,
        hit_breakpoint_ids: *mut VectorI32Allocator,
    ) {
        *(this as *mut DebugDelegate) = DebugDelegate::new();
        (*this).base.vptr = &raw const SKIP_LIST_BREAK_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).skipped_offset = skipped_offset;
        (*this).hit_offsets = hit_offsets;
        (*this).hit_breakpoint_ids = hit_breakpoint_ids;
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SKIP_LIST_BREAK_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        set_debug_delegate((*this).isolate as *mut v8_isolate::Isolate, std::ptr::null_mut::<DebugDelegate>());
        DebugDelegate::destroy(this as *mut DebugDelegate);
    }

    #[inline]
    pub unsafe fn should_be_skipped(
        this: *mut Self,
        script: Local<debug_interface::Script>,
        line: i32,
        column: i32,
    ) -> bool {
        line == 0 && column == (*this).skipped_offset
    }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        inspector_break_points_hit: *const VectorI32Allocator,
        break_reasons: EnumSet<BreakReason>,
    ) {
        rt::local!(frame_it = DebuggableStackFrameIterator::construct((*this).isolate));
        let summ: WasmFrameSummary = {
            rt::temp!(t, FrameSummary);
            FrameSummary::get_innermost(t.p(), DebuggableStackFrameIterator::frame(frame_it));
            *FrameSummary::as_wasm(t.live())
        };
        VectorI32Allocator::push_back_move_move((*this).hit_offsets, WasmFrameSummary::code_offset(&raw const summ));
        for id in rt::values(
            VectorI32Allocator::begin_const(inspector_break_points_hit).__i,
            VectorI32Allocator::end_const(inspector_break_points_hit).__i,
        ) {
            VectorI32Allocator::push_back((*this).hit_breakpoint_ids, id);
        }
        if VectorI32Allocator::size((*this).hit_offsets) == 1 {
            Debug::prepare_step(Isolate::debug((*this).isolate), StepAction::StepOver);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandlerVtable {
    pub destroy: unsafe fn(*mut SkipListBreakHandler),
    pub delete: unsafe fn(*mut SkipListBreakHandler),
    pub script_compiled: unsafe fn(*mut SkipListBreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut SkipListBreakHandler, usize, *const VectorI32Allocator, u32),
    pub break_on_instrumentation: unsafe fn(*mut SkipListBreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut SkipListBreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut SkipListBreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut SkipListBreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for SkipListBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SkipListBreakHandler) { SkipListBreakHandler::destroy(this) }
}

pub static SKIP_LIST_BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<SkipListBreakHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SkipListBreakHandlerVtable {
            destroy: SkipListBreakHandler::destroy,
            delete: |p0| unsafe {
                SkipListBreakHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            script_compiled: |p0, p1, p2| unsafe {
                DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                SkipListBreakHandler::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            break_on_instrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::break_on_instrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2) as i32
            },
            exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::exception_thrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    ExceptionType::exception_type(p5),
                )
            },
            is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::is_function_blackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            should_be_skipped: |p0, p1, p2, p3| unsafe {
                SkipListBreakHandler::should_be_skipped(p0, rt::same_bytes(p1), p2, p3)
            },
            should_enter_function: |p0, p1, p2, p3| unsafe {
                DebugDelegate::should_enter_function(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::breakpoint_condition_evaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

pub unsafe fn run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner_2::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        runner as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                11 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                3 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
            ] as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    let isolate = WasmRunnerBase::isolate(runner as *const WasmRunnerBase);
    let main_fun_wrapper = TestingModuleBuilder::wrap_code(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase),
    );
    // Set breakpoint at the first i32_const (offset 1) and second i32_const
    // (offset 3).
    let bp1 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        1,
        1,
    );
    let bp2 = set_breakpoint(
        runner as *mut WasmRunnerBase,
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
        3,
        3,
    );
    let func_offset = (*TestingModuleBuilder::get_function_at(
        WasmRunnerBase::builder(runner as *mut WasmRunnerBase),
        WasmRunnerBase::function_index(runner as *mut WasmRunnerBase) as i32,
    ))
    .code
    .offset() as i32;
    let skipped_module_offset = func_offset.wrapping_add(3);
    rt::scoped!(VectorI32Allocator, hit_offsets = VectorI32Allocator::new());
    rt::scoped!(VectorI32Allocator, hit_breakpoint_ids = VectorI32Allocator::new());
    rt::object!(
        handler = SkipListBreakHandler::construct(
            isolate,
            skipped_module_offset,
            &raw mut hit_offsets,
            &raw mut hit_breakpoint_ids
        )
    );
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(contexts::Context::global_object(Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::<Object>::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(main_fun_wrapper),
        global,
        ConstVector::<DirectHandle<Object>>::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
    // Stepping from offset 1 with offset 3 in the skip list must still pause at
    // the user breakpoint at offset 3 and report both breakpoints as hit.
    rt::object!(
        expected_offsets = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
            __begin: &[1i32, 3] as *const [i32; 2] as *const i32,
            __size: 2
        })
    );
    rt::object!(
        expected_bp_ids = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
            __begin: &[BreakPoint::id(bp1.arrow().arrow()), BreakPoint::id(bp2.arrow().arrow())] as *const [i32; 2]
                as *const i32,
            __size: 2
        })
    );
    let _cmp =
        cmp_eq_impl_7::<*const VectorI32Allocator, i32, allocator<i32>>(expected_offsets, &raw const hit_offsets);
    rt::check!(_cmp, v8_fatal, c"expected_offsets == hit_offsets");
    let _cmp =
        cmp_eq_impl_7::<*const VectorI32Allocator, i32, allocator<i32>>(expected_bp_ids, &raw const hit_breakpoint_ids);
    rt::check!(_cmp, v8_fatal, c"expected_bp_ids == hit_breakpoint_ids");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_stepping_with_skip_list_hits_breakpoint_test_test_info()
{
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest,
                        >::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_stepping_with_skip_list_hits_breakpoint_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    pub base: WasmExecutionTestBase,
}

impl WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_stepping_with_skip_list_hits_breakpoint_test_test_info()
 {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmBreakpointsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>>(TestFactoryImplVtable::<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_stepping_with_skip_list_hits_breakpoint_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable {
        destroy: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable {
    pub destroy: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub delete: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub set_up: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub tear_down: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub test_body: unsafe fn(*mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest),
    pub setup: unsafe fn(
        *mut WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable {
        destroy: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::destroy,
        delete: |p0| unsafe {
            WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
