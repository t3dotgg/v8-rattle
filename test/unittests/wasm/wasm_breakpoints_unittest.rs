// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-breakpoints-unittest.cc

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::enum_set::BreakReasons;
use crate::src::base::logging::check;
use crate::src::debug::debug_interface;
use crate::src::debug::debug::StepAction;
use crate::src::debug::debug_interface::{DebugDelegate, ExceptionType, set_debug_delegate};
use crate::src::debug::interface_types::Location;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, WasmFrameSummary};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::wasm::wasm_value::WasmValue;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_macro_gen::to_byte_module_type_index;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::wasm_run_utils::{TestExecutionTier, WasmRunnerBase, test_execution_tier};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "unittests")]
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
    UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest,
};
#[cfg(feature = "unittests")]
use crate::src::base::logging::check_ne_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_wasm_val_wrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::wasm::wasm_breakpoints_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::wasm::wasm_breakpoints_unittest::{wasm_vec_f64, wasm_vec_i32, wasm_vec_isize};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function_6;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{make_unique, shared_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_eq, check_eq_2, check_eq_3, check_gt_2, cmp_eq_impl_3, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::bit_cast;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::{Vector, vector_of_2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::signature::FunctionSig;
#[cfg(not(feature = "libv8.so"))]
use crate::src::debug::interface_types::BreakLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::execution::Execution;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::frames::WasmFrame;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::debug_objects::BreakPoint;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::managed::{CppGCManagedPtr, TypeIdForManaged};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::TaggedObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{ValueType, WASM_F32, WASM_F64, WASM_I32, WASM_I64};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_constants::VOID_CODE;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_engine::get_wasm_engine;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_objects::{WasmModuleObject, WasmScript};
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_F32_S_CONVERT_I32, EXPR_F64_CONST,
    EXPR_F64_DIV, EXPR_F64_S_CONVERT_I64, EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_GE_U, EXPR_I32_SUB, EXPR_I64_CONST,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP, EXPR_NOP, EXPR_RETURN,
};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::flag_utils::FlagScope;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

#[cfg(feature = "unittests")]
pub unsafe fn translate_location(runner: Ptr<WasmRunnerBase>, loc: Ptr<Location>) -> Location {
    // Convert locations from {func_index, offset_in_func} to
    // {0, offset_in_module}.
    let func_index = loc.get_line_number();
    let func_offset = runner.builder().get_function_at(func_index).code.offset() as i32;
    let offset = loc.get_column_number().wrapping_add(func_offset);
    rt::local!(v = Location::construct_with_line_number(0, offset));
    *v
}

#[cfg(feature = "unittests")]
pub unsafe fn check_locations(
    runner: Ptr<WasmRunnerBase>,
    native_module: Ptr<NativeModule>,
    start: Location,
    end: Location,
    expected_locations_init: initializer_list<Location>,
) {
    rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
    rt::scoped!(vector<Location, allocator<Location>>, expected_locations = vector::<Location, allocator<Location>>::new());
    for loc in rt::values(expected_locations_init.begin(), expected_locations_init.end()) {
        expected_locations.push_back_move(translate_location(runner, loc.p()));
    }
    let success = WasmScript::get_possible_breakpoints(
        native_module,
        Ptr::to(&mut translate_location(runner, start.p())),
        Ptr::to(&mut translate_location(runner, end.p())),
        locations.p(),
    );
    check!(success, c"success");
    rt::printf(c"got %d locations: ".p(), rt::va!(locations.size() as i32));
    let mut i: usize = 0;
    let e = locations.size();
    while i != e {
        rt::printf(
            c"%s<%d,%d>".p(),
            rt::va!(
                if i == 0 { Ptr::new(rt::EMPTY.as_ptr()) } else { c", ".p() },
                locations.index_mut(i).get_line_number(),
                locations.index_mut(i).get_column_number()
            ),
        );
        i = i.wrapping_add(1);
    }
    rt::printf(c"\n".p(), rt::va!());
    check_eq!(expected_locations.size(), locations.size(), c"expected_locations.size() == locations.size()");
    let mut i: usize = 0;
    let e = locations.size();
    while i != e {
        check_eq!(
            expected_locations.index_mut(i).get_line_number(),
            locations.index_mut(i).get_line_number(),
            c"expected_locations[i].GetLineNumber() == locations[i].GetLineNumber()"
        );
        check_eq!(
            expected_locations.index_mut(i).get_column_number(),
            locations.index_mut(i).get_column_number(),
            c"expected_locations[i].GetColumnNumber() == locations[i].GetColumnNumber()"
        );
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn check_locations_fail(
    runner: Ptr<WasmRunnerBase>,
    native_module: Ptr<NativeModule>,
    start: Location,
    end: Location,
) {
    rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
    let success = WasmScript::get_possible_breakpoints(
        native_module,
        Ptr::to(&mut translate_location(runner, start.p())),
        Ptr::to(&mut translate_location(runner, end.p())),
        locations.p(),
    );
    check!(!success, c"!success");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandler {
    pub base: DebugDelegate,
    pub isolate: Ptr<Isolate>,
    pub count: i32,
    pub expected_breaks: vector<BreakHandlerBreakPoint, allocator<BreakHandlerBreakPoint>>,
}

#[cfg(feature = "unittests")]
rt::derives!(BreakHandler, base: DebugDelegate);

#[cfg(feature = "unittests")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BreakHandlerAction {
    Continue = 3,
    StepOver = 1,
    StepInto,
    StepOut = 0,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandlerBreakPoint {
    pub position: i32,
    pub action: BreakHandlerAction,
    pub pre_action: function_6,
}

#[cfg(feature = "unittests")]
impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn construct(&self, position: i32, action: BreakHandlerAction) {
        self.m().position = position;
        self.m().action = action;
        self.pre_action.construct(BreakPointClosure { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakPointClosure {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn new(position: i32, action: BreakHandlerAction, pre_action: Ptr<function_6>) -> Self {
        Self { position, action, pre_action: function_6::new_copy(pre_action) }
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BreakHandlerBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandlerBreakPoint) { BreakHandlerBreakPoint::destroy(&*this) }
}

#[cfg(feature = "unittests")]
impl BreakHandlerBreakPoint {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { position: other.position, action: other.action, pre_action: function_6::new_copy(other.pre_action.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.pre_action.destroy(); }
}

#[cfg(feature = "unittests")]
impl BreakHandler {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, expected_breaks: initializer_list<BreakHandlerBreakPoint>) {
        *self.p().cast::<DebugDelegate>().m() = DebugDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(BREAK_HANDLER_VTABLE));
        self.m().isolate = isolate;
        self.m().count = 0;
        self.m().expected_breaks = vector::from_initializer_list_initializer_list(expected_breaks);
        set_debug_delegate(self.isolate.cast(), self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BREAK_HANDLER_VTABLE));
        // Check that all expected breakpoints have been hit.
        check_eq_2!(self.count, self.expected_breaks.size(), c"count_ == expected_breaks_.size()");
        set_debug_delegate(self.isolate.cast(), Ptr::null());
        self.expected_breaks.destroy_2();
        DebugDelegate::destroy(self);
    }

    #[inline]
    pub unsafe fn break_program_requested(
        &self,
        paused_context: Local<Context>,
        p2: Ptr<vector<i32, allocator<i32>>>,
        break_reasons: BreakReasons,
    ) {
        rt::printf(c"Break #%d\n".p(), rt::va!(self.count));
        check_gt_2!(self.expected_breaks.size(), self.count, c"expected_breaks_.size() > count_");
        // Check the current position.
        rt::local!(frame_it = DebuggableStackFrameIterator::construct(self.isolate));
        let summ: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame_it.frame()));
            *t.as_wasm()
        };
        check_eq!(
            self.expected_breaks.index_mut(self.count as usize).position,
            summ.code_offset(),
            c"expected_breaks_[count_].position == summ.code_offset()"
        );
        self.expected_breaks.index_mut(self.count as usize).pre_action.call();
        let next_action = self.expected_breaks.index_mut(self.count as usize).action;
        match next_action {
            BreakHandlerAction::Continue => {}
            BreakHandlerAction::StepOver | BreakHandlerAction::StepInto | BreakHandlerAction::StepOut => {
                self.isolate.debug().prepare_step(StepAction::from_raw(next_action as i8));
            }
        }
        self.m().count = self.count.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakHandlerVtable {
    pub destroy: unsafe fn(*mut BreakHandler),
    pub delete: unsafe fn(*mut BreakHandler),
    pub script_compiled: unsafe fn(*mut BreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut BreakHandler, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut BreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut BreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut BreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut BreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut BreakHandler, usize, i32, bool, usize),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakHandler) { BreakHandler::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<BreakHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BreakHandlerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        script_compiled: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).script_compiled(rt::same_bytes(p1), p2)
        },
        break_program_requested: |p0, p1, p2, p3| unsafe {
            (*p0).break_program_requested(rt::same_bytes(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        break_on_instrumentation: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).break_on_instrumentation(rt::same_bytes(p1), p2) as i32
        },
        exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).exception_thrown(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                ExceptionType::from_raw(p5),
            )
        },
        is_function_blackboxed: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).is_function_blackboxed(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        should_be_skipped: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).should_be_skipped(rt::same_bytes(p1), p2, p3)
        },
        should_enter_function: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
        },
        breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut DebugDelegate).breakpoint_condition_evaluated(
                rt::same_bytes(p1),
                p2,
                p3,
                rt::same_bytes(p4),
            )
        },
    },
},));

#[cfg(feature = "unittests")]
rt::forward!(BreakHandlerBreakPoint as NewWithZone<Ptr<BreakHandlerBreakPoint>, false, (), (), (), false>: new(other: Ptr<BreakHandlerBreakPoint>) -> Self = Self::new_copy);

#[cfg(feature = "unittests")]
pub unsafe fn set_breakpoint(
    runner: Ptr<WasmRunnerBase>,
    function_index: i32,
    byte_offset: i32,
    mut expected_set_byte_offset: i32,
) -> Handle_2<BreakPoint> {
    runner.switch_to_debug();
    let func_offset = runner.builder().get_function_at(function_index).code.offset() as i32;
    let mut code_offset = func_offset.wrapping_add(byte_offset);
    if expected_set_byte_offset == -1 {
        expected_set_byte_offset = byte_offset;
    }
    let instance = runner.builder().instance_object();
    let script = <DirectHandle<Script>>::with_object(instance.module_object().script(), runner.isolate());
    let break_point = runner.isolate().factory().new_break_point(
        {
            let v = *BREAK_INDEX.p();
            *BREAK_INDEX.p().m() = v.wrapping_add(1);
            v
        },
        DirectHandle::from_handle_internalized_string(runner.isolate().factory().empty_string()),
    );
    check!(
        WasmScript::set_break_point(script, code_offset.p(), DirectHandle::from_handle(break_point)),
        c"WasmScript::SetBreakPoint(script, &code_offset, break_point)"
    );
    break_point
}

pub static BREAK_INDEX: rt::Global<i32> = rt::Global::new(0);

#[cfg(feature = "unittests")]
pub unsafe fn clear_breakpoint(
    runner: Ptr<WasmRunnerBase>,
    function_index: i32,
    byte_offset: i32,
    break_point: DirectHandle<BreakPoint>,
) {
    let func_offset = runner.builder().get_function_at(function_index).code.offset() as i32;
    let code_offset = func_offset.wrapping_add(byte_offset);
    let instance = runner.builder().instance_object();
    let script = <DirectHandle<Script>>::with_object(instance.module_object().script(), runner.isolate());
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
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.val.eq(other.val.p()) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandler {
    pub base: DebugDelegate,
    pub isolate: Ptr<Isolate>,
    pub count: i32,
    pub expected_values: vector<BreakpointValues, allocator<BreakpointValues>>,
}

#[cfg(feature = "unittests")]
rt::derives!(CollectValuesBreakHandler, base: DebugDelegate);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakpointValues {
    pub locals: vector<WasmValue, allocator<WasmValue>>,
    pub stack: vector<WasmValue, allocator<WasmValue>>,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for BreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakpointValues) { BreakpointValues::destroy(&*this) }
}

#[cfg(feature = "unittests")]
impl BreakpointValues {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { locals: vector::new_copy(other.locals.p()), stack: vector::new_copy(other.stack.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.stack.destroy();
        self.locals.destroy();
    }
}

#[cfg(feature = "unittests")]
impl CollectValuesBreakHandler {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, expected_values: initializer_list<BreakpointValues>) {
        *self.p().cast::<DebugDelegate>().m() = DebugDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(COLLECT_VALUES_BREAK_HANDLER_VTABLE));
        self.m().isolate = isolate;
        self.m().count = 0;
        self.m().expected_values = vector::from_initializer_list_initializer_list(expected_values);
        set_debug_delegate(self.isolate.cast(), self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COLLECT_VALUES_BREAK_HANDLER_VTABLE));
        set_debug_delegate(self.isolate.cast(), Ptr::null());
        self.expected_values.destroy_2();
        DebugDelegate::destroy(self);
    }

    #[inline]
    pub unsafe fn break_program_requested(
        &self,
        paused_context: Local<Context>,
        p2: Ptr<vector<i32, allocator<i32>>>,
        break_reasons: BreakReasons,
    ) {
        rt::printf(c"Break #%d\n".p(), rt::va!(self.count));
        check_gt_2!(self.expected_values.size(), self.count, c"expected_values_.size() > count_");
        let expected = self.expected_values.index_mut(self.count as usize);
        self.m().count = self.count.wrapping_add(1);
        let _handles = rt::scoped(HandleScope::new(self.isolate));
        rt::local!(frame_it = DebuggableStackFrameIterator::construct(self.isolate));
        let frame = WasmFrame::cast(frame_it.frame().cast());
        let debug_info = frame.native_module().get_debug_info();
        let num_locals = debug_info.get_num_locals(frame.pc(), self.isolate);
        check_eq_3!(expected.locals.size(), num_locals, c"expected.locals.size() == num_locals");
        for i in 0..num_locals {
            let local_value = debug_info.get_local_value(i, frame.pc(), frame.fp(), frame.callee_fp(), self.isolate);
            let _cmp = cmp_eq_impl_wasm_val_wrapper(
                Ptr::to(&mut WasmValWrapper { val: *expected.locals.index_mut(i as usize) }),
                Ptr::to(&mut WasmValWrapper { val: local_value }),
            );
            rt::check!(_cmp, v8_fatal, c"WasmValWrapper{expected.locals[i]} == WasmValWrapper{local_value}");
        }
        let stack_depth = debug_info.get_stack_depth(frame.pc(), self.isolate);
        check_eq_3!(expected.stack.size(), stack_depth, c"expected.stack.size() == stack_depth");
        for i in 0..stack_depth {
            let stack_value = debug_info.get_stack_value(i, frame.pc(), frame.fp(), frame.callee_fp(), self.isolate);
            let _cmp = cmp_eq_impl_wasm_val_wrapper(
                Ptr::to(&mut WasmValWrapper { val: *expected.stack.index_mut(i as usize) }),
                Ptr::to(&mut WasmValWrapper { val: stack_value }),
            );
            rt::check!(_cmp, v8_fatal, c"WasmValWrapper{expected.stack[i]} == WasmValWrapper{stack_value}");
        }
        self.isolate.debug().prepare_step(StepAction::StepInto);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectValuesBreakHandlerVtable {
    pub destroy: unsafe fn(*mut CollectValuesBreakHandler),
    pub delete: unsafe fn(*mut CollectValuesBreakHandler),
    pub script_compiled: unsafe fn(*mut CollectValuesBreakHandler, usize, bool),
    pub break_program_requested:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut CollectValuesBreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut CollectValuesBreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function:
        unsafe fn(*mut CollectValuesBreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut CollectValuesBreakHandler, usize, i32, bool, usize),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CollectValuesBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectValuesBreakHandler) { CollectValuesBreakHandler::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static COLLECT_VALUES_BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<CollectValuesBreakHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectValuesBreakHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            script_compiled: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).script_compiled(rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                (*p0).break_program_requested(rt::same_bytes(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            break_on_instrumentation: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).break_on_instrumentation(rt::same_bytes(p1), p2) as i32
            },
            exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).exception_thrown(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    ExceptionType::from_raw(p5),
                )
            },
            is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).is_function_blackboxed(
                    rt::same_bytes(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                )
            },
            should_be_skipped: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).should_be_skipped(rt::same_bytes(p1), p2, p3)
            },
            should_enter_function: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
            },
            breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).breakpoint_condition_evaluated(
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

#[cfg(feature = "unittests")]
rt::forward!(BreakpointValues as NewWithZone<Ptr<BreakpointValues>, false, (), (), (), false>: new(other: Ptr<BreakpointValues>) -> Self = Self::new_copy);

pub trait Construct<T>: Sized {
    unsafe fn construct(&self, v: T);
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

#[cfg(feature = "unittests")]
pub unsafe fn wasm_vec<Args0: Copy>(ret: Ptr<vector<WasmValue, allocator<WasmValue>>>, args: Args0)
where
    WasmValue: Construct<Args0>,
{
    let arr = array::<WasmValue, 1> { __elems: [make_wasm_val(args)] };
    *ret.m() = vector::with_first_first_wrap_iter(arr.begin_mut(), arr.end_mut());
}

pub unsafe fn get_int_return_value(retval: MaybeDirectHandle<Object>) -> i32 {
    check!(!retval.is_null(), c"!retval.is_null()");
    let mut result: i32 = 0;
    check!(
        Object::to_int32_object(retval.to_handle_checked_2().deref_object(), result.p()),
        c"Object::ToInt32(*retval.ToHandleChecked(), &result)"
    );
    result
}

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_collect_possible_breakpoints(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    runner.build(initializer_list::of(&[
        EXPR_NOP as u8,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_ADD as u8,
    ]));
    let instance = runner.builder().instance_object().deref();
    rt::scoped!(CppGCManagedPtr<NativeModule>, native_module = instance.module_object().native_module());
    let _locations = rt::scoped(vector::<Location, allocator<Location>>::new());
    // Check all locations for function 0.
    {
        rt::local!(t, [Location; 5]);
        check_locations(
            runner.cast(),
            native_module.raw(),
            {
                rt::local!(v = Location::construct_with_line_number(0, 0));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 10));
                *v
            },
            initializer_list::<Location>::of(
                ({
                    t.cast::<Location>().construct_with_line_number(0, 1);
                    t.cast::<Location>().add(1).construct_with_line_number(0, 2);
                    t.cast::<Location>().add(2).construct_with_line_number(0, 4);
                    t.cast::<Location>().add(3).construct_with_line_number(0, 6);
                    t.cast::<Location>().add(4).construct_with_line_number(0, 7);
                    t
                })
                .raw(),
            ),
        );
    }
    // Check a range ending at an instruction.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner.cast(),
            native_module.raw(),
            {
                rt::local!(v = Location::construct_with_line_number(0, 2));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 4));
                *v
            },
            initializer_list::<Location>::of(
                ({
                    t.p().cast::<Location>().construct_with_line_number(0, 2);
                    t.p()
                })
                .raw(),
            ),
        );
    }
    // Check a range ending one behind an instruction.
    {
        let mut t = rt::room!([Location; 2]);
        check_locations(
            runner.cast(),
            native_module.raw(),
            {
                rt::local!(v = Location::construct_with_line_number(0, 2));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 5));
                *v
            },
            initializer_list::<Location>::of(
                ({
                    t.p().cast::<Location>().construct_with_line_number(0, 2);
                    t.p().cast::<Location>().add(1).construct_with_line_number(0, 4);
                    t.p()
                })
                .raw(),
            ),
        );
    }
    // Check a range starting at an instruction.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner.cast(),
            native_module.raw(),
            {
                rt::local!(v = Location::construct_with_line_number(0, 7));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 8));
                *v
            },
            initializer_list::<Location>::of(
                ({
                    t.p().cast::<Location>().construct_with_line_number(0, 7);
                    t.p()
                })
                .raw(),
            ),
        );
    }
    // Check from an instruction to beginning of next function.
    {
        let mut t = rt::room!([Location; 1]);
        check_locations(
            runner.cast(),
            native_module.raw(),
            {
                rt::local!(v = Location::construct_with_line_number(0, 7));
                *v
            },
            {
                rt::local!(v = Location::construct_with_line_number(0, 10));
                *v
            },
            initializer_list::<Location>::of(
                ({
                    t.p().cast::<Location>().construct_with_line_number(0, 7);
                    t.p()
                })
                .raw(),
            ),
        );
    }
    // Check from end of one function (no valid instruction position) to beginning
    // of next function. Must be empty, but not fail.
    check_locations(
        runner.cast(),
        native_module.raw(),
        {
            rt::local!(v = Location::construct_with_line_number(0, 8));
            *v
        },
        {
            rt::local!(v = Location::construct_with_line_number(0, 10));
            *v
        },
        initializer_list::new(),
    );
    // Check from one after the end of the function. Must fail.
    check_locations_fail(
        runner.cast(),
        native_module.raw(),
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_collect_possible_breakpoints(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmCollectPossibleBreakpoints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 282)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 282), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 282), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_collect_possible_breakpoints_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_collect_possible_breakpoints(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_collect_possible_breakpoints_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmCollectPossibleBreakpoints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 282)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 282), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 282), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_collect_possible_breakpoints_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmCollectPossibleBreakpointsTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_COLLECT_POSSIBLE_BREAKPOINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmCollectPossibleBreakpointsTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_simple_break(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    runner.build(initializer_list::of(&[
        EXPR_NOP as u8,
        EXPR_I32_CONST as u8,
        11 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        3 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_ADD as u8,
    ]));
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    set_breakpoint(runner.cast(), runner.function_index() as i32, 4, 4);
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        count_breaks.construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                ({
                    t.p().cast::<BreakHandlerBreakPoint>().construct(4, BreakHandlerAction::Continue);
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_simple_break(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_break_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmSimpleBreak".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 311), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_break_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_simple_break(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_break_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmSimpleBreak".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 311), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_break_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSimpleBreakTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSimpleBreakTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_non_breakable_position(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    runner.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        ((1024i32 >> 7) & ((1 << 7) - 1)) as u8,
        EXPR_RETURN as u8,
    ]));
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    set_breakpoint(runner.cast(), runner.function_index() as i32, 2, 4);
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        count_breaks.construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                ({
                    t.p().cast::<BreakHandlerBreakPoint>().construct(4, BreakHandlerAction::Continue);
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(1024, get_int_return_value(retval), c"1024 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_non_breakable_position(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_non_breakable_position_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmNonBreakablePosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 329), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_non_breakable_position_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_non_breakable_position(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_non_breakable_position_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmNonBreakablePosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 329), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_non_breakable_position_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmNonBreakablePositionTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_NON_BREAKABLE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmNonBreakablePositionTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_simple_stepping(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    runner.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        11 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        3 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_ADD as u8,
    ]));
    let isolate = runner.isolate();
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    // Set breakpoint at the first i32_const.
    set_breakpoint(runner.cast(), runner.function_index() as i32, 1, 1);
    // i32_const
    // i32_const
    // I32Add
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 3]);
        count_breaks.construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                ({
                    let a = t.p().cast::<BreakHandlerBreakPoint>();
                    a.construct(1, BreakHandlerAction::StepOver);
                    a.add(1).construct(3, BreakHandlerAction::StepOver);
                    a.add(2).construct(5, BreakHandlerAction::Continue);
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_simple_stepping(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_stepping_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmSimpleStepping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 347), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_simple_stepping_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_simple_stepping(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_stepping_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmSimpleStepping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 347), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_simple_stepping_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_SIMPLE_STEPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSimpleSteppingTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_SIMPLE_STEPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSimpleSteppingTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_step_in_and_out(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner::<i32, i32>::construct(execution_tier));
    runner.switch_to_debug();
    let f2 = runner.new_function::<()>(Ptr::null());
    f2.allocate_local(WASM_I32.to_value_type());
    // Call f2 via indirect call, because a direct call requires f2 to exist when
    // we compile main, but we need to compile main first so that the order of
    // functions in the code section matches the function indexes.

    // return arg0
    runner.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_RETURN as u8]));
    // for (int i = 0; i < 10; ++i) { f2(i); }
    f2.build(initializer_list::of(&[
        EXPR_LOOP as u8,
        VOID_CODE,
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_I32_CONST as u8,
        10 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_GE_U as u8,
        EXPR_BR_IF as u8,
        0,
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_SUB as u8,
        EXPR_LOCAL_SET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_CALL_FUNCTION as u8,
        runner.function_index() as u8,
        EXPR_DROP as u8,
        EXPR_BR as u8,
        1,
        EXPR_END as u8,
    ]));
    let isolate = runner.isolate();
    let main_fun_wrapper = runner.builder().wrap_code(f2.function_index());
    // Set first breakpoint on the local_get (offset 19) before the Call.
    set_breakpoint(runner.cast(), f2.function_index() as i32, 19, 19);
    // local_get
    // Call
    // in f2
    // After Call
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 4]);
        count_breaks.construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                ({
                    let a = t.p().cast::<BreakHandlerBreakPoint>();
                    a.construct(19, BreakHandlerAction::StepInto);
                    a.add(1).construct(21, BreakHandlerAction::StepInto);
                    a.add(2).construct(1, BreakHandlerAction::StepOut);
                    a.add(3).construct(23, BreakHandlerAction::Continue);
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    check!(
        !Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
            global,
            Vector::new()
        )
        .is_null(),
        c"!Execution::Call(isolate, main_fun_wrapper, global, {}).is_null()"
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_step_in_and_out(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_step_in_and_out_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmStepInAndOut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 371), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_step_in_and_out_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_step_in_and_out(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_step_in_and_out_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmStepInAndOut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 371), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_step_in_and_out_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEP_IN_AND_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmStepInAndOutTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEP_IN_AND_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmStepInAndOutTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_get_locals_and_stack(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner::<(), i32>::construct(execution_tier));
    runner.allocate_local(WASM_I64.to_value_type());
    runner.allocate_local(WASM_F32.to_value_type());
    runner.allocate_local(WASM_F64.to_value_type());
    // set [1] to 17
    // set [2] to <arg0> = 7
    // set [3] to <arg1>/2 = 8.5
    runner.build(initializer_list::of(&[
        EXPR_I64_CONST as u8,
        17 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_SET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_F32_S_CONVERT_I32 as u8,
        EXPR_LOCAL_SET as u8,
        2,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_F64_S_CONVERT_I64 as u8,
        EXPR_F64_CONST as u8,
        bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 8) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 16) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 24) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 32) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 40) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 48) as u8,
        (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 56) as u8,
        EXPR_F64_DIV as u8,
        EXPR_LOCAL_SET as u8,
        3,
    ]));
    let isolate = runner.isolate();
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    // Set breakpoint at the first instruction (7 bytes for local decls: num
    // entries + 3x<count, type>).
    set_breakpoint(runner.cast(), runner.function_index() as i32, 7, 7);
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
        break_handler.construct(
            isolate,
            initializer_list::<BreakpointValues>::of(
                ({
                    let a = t.p().cast::<BreakpointValues>();
                    wasm_vec_i32(a.locals.p(), 7, 0, 0.0, 0.0);
                    wasm_breakpoints_unittest::wasm_vec(a.stack.p());
                    let v = a.add(1);
                    wasm_vec_i32(v.locals.p(), 7, 0, 0.0, 0.0);
                    wasm_vec_isize(v.stack.p(), 17);
                    let v_2 = a.add(2);
                    wasm_vec_i32(v_2.locals.p(), 7, 17, 0.0, 0.0);
                    wasm_breakpoints_unittest::wasm_vec(v_2.stack.p());
                    let v_3 = a.add(3);
                    wasm_vec_i32(v_3.locals.p(), 7, 17, 0.0, 0.0);
                    wasm_vec(v_3.stack.p(), 7);
                    let v_4 = a.add(4);
                    wasm_vec_i32(v_4.locals.p(), 7, 17, 0.0, 0.0);
                    wasm_vec::<f32>(v_4.stack.p(), 7.0);
                    let v_5 = a.add(5);
                    wasm_vec_i32(v_5.locals.p(), 7, 17, 7.0, 0.0);
                    wasm_breakpoints_unittest::wasm_vec(v_5.stack.p());
                    let v_6 = a.add(6);
                    wasm_vec_i32(v_6.locals.p(), 7, 17, 7.0, 0.0);
                    wasm_vec_isize(v_6.stack.p(), 17);
                    let v_7 = a.add(7);
                    wasm_vec_i32(v_7.locals.p(), 7, 17, 7.0, 0.0);
                    wasm_vec(v_7.stack.p(), 17.0);
                    let v_8 = a.add(8);
                    wasm_vec_i32(v_8.locals.p(), 7, 17, 7.0, 0.0);
                    wasm_vec_f64(v_8.stack.p(), 17.0, 2.0);
                    let v_9 = a.add(9);
                    wasm_vec_i32(v_9.locals.p(), 7, 17, 7.0, 0.0);
                    wasm_vec(v_9.stack.p(), 8.5);
                    let v_10 = a.add(10);
                    wasm_vec_i32(v_10.locals.p(), 7, 17, 7.0, 8.5);
                    wasm_breakpoints_unittest::wasm_vec(v_10.stack.p());
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _break_handler = rt::guard(break_handler);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
            Smi::from_int(7),
            isolate,
        ))];
    check!(
        !Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
            global,
            vector_of_2(args.p()).to_vector()
        )
        .is_null(),
        c"!Execution::Call(isolate, main_fun_wrapper, global, base::VectorOf(args)) .is_null()"
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_get_locals_and_stack(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_get_locals_and_stack_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmGetLocalsAndStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 410)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 410), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_get_locals_and_stack_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_get_locals_and_stack(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_get_locals_and_stack_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmGetLocalsAndStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 410)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 410), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_get_locals_and_stack_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmGetLocalsAndStackTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_GET_LOCALS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmGetLocalsAndStackTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_remove_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    runner.build(initializer_list::of(&[
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_I32_CONST as u8,
        14 & (1u8 << 7).wrapping_sub(1),
    ]));
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    set_breakpoint(runner.cast(), runner.function_index() as i32, 1, 1);
    set_breakpoint(runner.cast(), runner.function_index() as i32, 2, 2);
    let to_delete = set_breakpoint(runner.cast(), runner.function_index() as i32, 3, 3);
    set_breakpoint(runner.cast(), runner.function_index() as i32, 4, 4);
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 3]);
        let a = t_2.p().cast::<BreakHandlerBreakPoint>();
        a.construct(1, BreakHandlerAction::Continue);
        *t.p().m() = rt::function!(move || {
            clear_breakpoint(runner.cast(), runner.function_index() as i32, 3, DirectHandle::from_handle(to_delete));
        });
        *a.add(1).m() = BreakHandlerBreakPoint::new(2, BreakHandlerAction::Continue, t.live());
        a.add(2).construct(4, BreakHandlerAction::Continue);
        count_breaks.construct(isolate, initializer_list::<BreakHandlerBreakPoint>::of(t_2.live().raw()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_remove_break_point(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmRemoveBreakPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 457)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 457), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_break_point_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_remove_break_point(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmRemoveBreakPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 457)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 457), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_break_point_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveBreakPointTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveBreakPointTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_remove_last_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    runner.build(initializer_list::of(&[
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_I32_CONST as u8,
        14 & (1u8 << 7).wrapping_sub(1),
    ]));
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    set_breakpoint(runner.cast(), runner.function_index() as i32, 1, 1);
    set_breakpoint(runner.cast(), runner.function_index() as i32, 2, 2);
    let to_delete = set_breakpoint(runner.cast(), runner.function_index() as i32, 3, 3);
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, function_6);
        rt::temp!(t_2, [BreakHandlerBreakPoint; 2]);
        let a = t_2.p().cast::<BreakHandlerBreakPoint>();
        a.construct(1, BreakHandlerAction::Continue);
        *t.p().m() = rt::function!(move || {
            clear_breakpoint(runner.cast(), runner.function_index() as i32, 3, DirectHandle::from_handle(to_delete));
        });
        *a.add(1).m() = BreakHandlerBreakPoint::new(2, BreakHandlerAction::Continue, t.live());
        count_breaks.construct(isolate, initializer_list::<BreakHandlerBreakPoint>::of(t_2.live().raw()));
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_remove_last_break_point(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_last_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmRemoveLastBreakPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 488)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 488), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_last_break_point_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_remove_last_break_point(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_last_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmRemoveLastBreakPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 488)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 488), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_last_break_point_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveLastBreakPointTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_LAST_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveLastBreakPointTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_remove_all_break_point(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    runner.build(initializer_list::of(&[
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_NOP as u8,
        EXPR_I32_CONST as u8,
        14 & (1u8 << 7).wrapping_sub(1),
    ]));
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    let bp1 = set_breakpoint(runner.cast(), runner.function_index() as i32, 1, 1);
    let bp2 = set_breakpoint(runner.cast(), runner.function_index() as i32, 2, 2);
    let bp3 = set_breakpoint(runner.cast(), runner.function_index() as i32, 3, 3);
    rt::object!(
        count_breaks = BreakHandler::construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                &rt::scoped([BreakHandlerBreakPoint::new(
                    1,
                    BreakHandlerAction::Continue,
                    Ptr::to(
                        &mut rt::scoped::<function_6>(rt::function!(move || {
                            clear_breakpoint(
                                runner.cast(),
                                runner.function_index() as i32,
                                1,
                                DirectHandle::from_handle(bp1),
                            );
                            clear_breakpoint(
                                runner.cast(),
                                runner.function_index() as i32,
                                3,
                                DirectHandle::from_handle(bp3),
                            );
                            clear_breakpoint(
                                runner.cast(),
                                runner.function_index() as i32,
                                2,
                                DirectHandle::from_handle(bp2),
                            );
                        }))
                        .0
                    )
                )])
                .0
            )
        )
    );
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_remove_all_break_point(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_all_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmRemoveAllBreakPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 516)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 516), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 516), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_remove_all_break_point_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_remove_all_break_point(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_all_break_point_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmRemoveAllBreakPoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 516)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 516), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 516), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_remove_all_break_point_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmRemoveAllBreakPointTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_REMOVE_ALL_BREAK_POINT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmRemoveAllBreakPointTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_break_in_post_mvp(execution_tier: TestExecutionTier) {
    // This test checks that we don't fail if experimental / post-MVP opcodes are
    // being used. There was a bug where we were trying to update the "detected"
    // features set, but we were passing a nullptr when compiling with
    // breakpoints.
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    // [] -> [i32, i32]
    let mut sig_types: [ValueType; 2] = [WASM_I32.to_value_type(), WASM_I32.to_value_type()];
    let mut sig = FunctionSig::new(2, 0, sig_types.p().cast());
    let sig_idx = runner.builder().add_signature(sig.p());
    let return_: i32 = 13;
    runner.build(initializer_list::of(&[
        EXPR_BLOCK as u8,
        to_byte_module_type_index(sig_idx),
        EXPR_I32_CONST as u8,
        13 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        23 & (1u8 << 7).wrapping_sub(1),
        EXPR_END as u8,
        EXPR_DROP as u8,
    ]));
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    set_breakpoint(runner.cast(), runner.function_index() as i32, 3, 3);
    rt::local!(count_breaks, BreakHandler);
    {
        rt::temp!(t, [BreakHandlerBreakPoint; 1]);
        count_breaks.construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                ({
                    t.p().cast::<BreakHandlerBreakPoint>().construct(3, BreakHandlerAction::Continue);
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(return_, get_int_return_value(retval), c"kReturn == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_break_in_post_mvp(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_break_in_post_mvp_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmBreakInPostMVP".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 546)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 546), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 546), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_break_in_post_mvp_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_break_in_post_mvp(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_break_in_post_mvp_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmBreakInPostMVP".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 546)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 546), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 546), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_break_in_post_mvp_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAK_IN_POST_MVP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmBreakInPostMVPTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAK_IN_POST_MVP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmBreakInPostMVPTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_regress10889(execution_tier: TestExecutionTier) {
    rt::object!(scope_print_wasm_code = FlagScope::<bool>::construct(V8_FLAGS.p().print_wasm_code.p(), true));
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    runner.build(initializer_list::of(&[EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1)]));
    set_breakpoint(runner.cast(), runner.function_index() as i32, 1, 1);
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffRegress10889Test, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    pub unsafe fn test_body(&self) { run_wasm_regress10889(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_regress10889_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Regress10889".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 578)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 578), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 578), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffRegress10889Test>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffRegress10889Test>::new_wasm_breakpoints_test_run_wasm_liftoff_regress10889_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanRegress10889Test, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    pub unsafe fn test_body(&self) { run_wasm_regress10889(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_regress10889_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Regress10889".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 578)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 578), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 578), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanRegress10889Test>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanRegress10889Test>::new_wasm_breakpoints_test_run_wasm_turbofan_regress10889_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffRegress10889Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanRegress10889Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_REGRESS10889_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffRegress10889TestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_REGRESS10889_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanRegress10889TestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_breakpoint_multiple_scripts(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    let isolate = runner.isolate();
    runner.build(initializer_list::of(&[
        EXPR_NOP as u8,
        EXPR_I32_CONST as u8,
        11 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        3 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_ADD as u8,
    ]));
    runner.switch_to_debug();
    let instance = runner.builder().instance_object();
    let module_object = <DirectHandle<WasmModuleObject>>::with_object(instance.module_object(), isolate);
    let script1 = <DirectHandle<Script>>::with_object(module_object.script(), isolate);
    rt::scoped!(
        shared_ptr<NativeModule>,
        native_module =
            module_object.managed_native_module().get::<{ TypeIdForManaged::<NativeModule>::VALUE as u32 }>()
    );
    let script2 =
        get_wasm_engine().get_or_create_script(isolate, native_module.p(), string_view::of(c"custom://other-url.wasm"));
    check_ne_2!(script1.deref(), script2.deref(), c"*script1 != *script2");
    let func_offset = runner.builder().get_function_at(runner.function_index() as i32).code.offset() as i32;
    let mut code_offset = func_offset.wrapping_add(1);
    let bp1 = <DirectHandle<BreakPoint>>::from_handle(
        isolate
            .factory()
            .new_break_point(1, DirectHandle::from_handle_internalized_string(isolate.factory().empty_string())),
    );
    let bp2 = <DirectHandle<BreakPoint>>::from_handle(
        isolate
            .factory()
            .new_break_point(2, DirectHandle::from_handle_internalized_string(isolate.factory().empty_string())),
    );
    let bp3 = <DirectHandle<BreakPoint>>::from_handle(
        isolate
            .factory()
            .new_break_point(3, DirectHandle::from_handle_internalized_string(isolate.factory().empty_string())),
    );
    // Set two breakpoints at the same offset on script1, and one on script2.
    check!(
        WasmScript::set_break_point(script1, code_offset.p(), bp1),
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp1)"
    );
    check!(
        WasmScript::set_break_point(script1, code_offset.p(), bp2),
        c"WasmScript::SetBreakPoint(script1, &code_offset, bp2)"
    );
    check!(
        WasmScript::set_break_point(script2, code_offset.p(), bp3),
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
        count_breaks.construct(
            isolate,
            initializer_list::<BreakHandlerBreakPoint>::of(
                ({
                    t.p().cast::<BreakHandlerBreakPoint>().construct(1, BreakHandlerAction::Continue);
                    t.live()
                })
                .raw(),
            ),
        );
    }
    let _count_breaks = rt::guard(count_breaks);
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let mut retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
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
    retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_breakpoint_multiple_scripts(test_execution_tier::LIFTOFF); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_breakpoint_multiple_scripts_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmBreakpointMultipleScripts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 585), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_breakpoint_multiple_scripts_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    pub unsafe fn test_body(&self) { run_wasm_wasm_breakpoint_multiple_scripts(test_execution_tier::TURBOFAN); }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_breakpoint_multiple_scripts_test_test_info() {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmBreakpointMultipleScripts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 585), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_breakpoint_multiple_scripts_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmBreakpointMultipleScriptsTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_BREAKPOINT_MULTIPLE_SCRIPTS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmBreakpointMultipleScriptsTestVtable {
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
pub struct SkipListBreakHandler {
    pub base: DebugDelegate,
    pub isolate: Ptr<Isolate>,
    pub skipped_offset: i32,
    pub hit_offsets: Ptr<vector<i32, allocator<i32>>>,
    pub hit_breakpoint_ids: Ptr<vector<i32, allocator<i32>>>,
}

rt::derives!(SkipListBreakHandler, base: DebugDelegate);

impl SkipListBreakHandler {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        skipped_offset: i32,
        hit_offsets: Ptr<vector<i32, allocator<i32>>>,
        hit_breakpoint_ids: Ptr<vector<i32, allocator<i32>>>,
    ) {
        *self.p().cast::<DebugDelegate>().m() = DebugDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(SKIP_LIST_BREAK_HANDLER_VTABLE));
        self.m().isolate = isolate;
        self.m().skipped_offset = skipped_offset;
        self.m().hit_offsets = hit_offsets;
        self.m().hit_breakpoint_ids = hit_breakpoint_ids;
        set_debug_delegate(self.isolate.cast(), self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SKIP_LIST_BREAK_HANDLER_VTABLE));
        set_debug_delegate(self.isolate.cast(), Ptr::null());
        DebugDelegate::destroy(self);
    }

    #[inline]
    pub unsafe fn should_be_skipped(&self, script: Local<debug_interface::Script>, line: i32, column: i32) -> bool {
        line == 0 && column == self.skipped_offset
    }

    #[inline]
    pub unsafe fn break_program_requested(
        &self,
        paused_context: Local<Context>,
        inspector_break_points_hit: Ptr<vector<i32, allocator<i32>>>,
        break_reasons: BreakReasons,
    ) {
        rt::local!(frame_it = DebuggableStackFrameIterator::construct(self.isolate));
        let summ: WasmFrameSummary = {
            rt::object!(t = FrameSummary::get_innermost(frame_it.frame()));
            *t.as_wasm()
        };
        self.hit_offsets.push_back_move(summ.code_offset());
        for id in rt::values(inspector_break_points_hit.begin().__i, inspector_break_points_hit.end().__i) {
            self.hit_breakpoint_ids.push_back_copy(id);
        }
        if self.hit_offsets.size() == 1 {
            self.isolate.debug().prepare_step(StepAction::StepOver);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkipListBreakHandlerVtable {
    pub destroy: unsafe fn(*mut SkipListBreakHandler),
    pub delete: unsafe fn(*mut SkipListBreakHandler),
    pub script_compiled: unsafe fn(*mut SkipListBreakHandler, usize, bool),
    pub break_program_requested: unsafe fn(*mut SkipListBreakHandler, usize, *const vector<i32, allocator<i32>>, u32),
    pub break_on_instrumentation: unsafe fn(*mut SkipListBreakHandler, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut SkipListBreakHandler, usize, usize, usize, bool, u32),
    pub is_function_blackboxed: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut SkipListBreakHandler, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut SkipListBreakHandler, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut SkipListBreakHandler, usize, i32, bool, usize),
}

impl rt::Destroy for SkipListBreakHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SkipListBreakHandler) { SkipListBreakHandler::destroy(&*this) }
}

pub static SKIP_LIST_BREAK_HANDLER_VTABLE: rt::Const<(rt::VTable<SkipListBreakHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SkipListBreakHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            script_compiled: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).script_compiled(rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                (*p0).break_program_requested(rt::same_bytes(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            break_on_instrumentation: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).break_on_instrumentation(rt::same_bytes(p1), p2) as i32
            },
            exception_thrown: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).exception_thrown(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    ExceptionType::from_raw(p5),
                )
            },
            is_function_blackboxed: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).is_function_blackboxed(
                    rt::same_bytes(p1),
                    Ptr::new(p2),
                    Ptr::new(p3),
                )
            },
            should_be_skipped: |p0, p1, p2, p3| unsafe { (*p0).should_be_skipped(rt::same_bytes(p1), p2, p3) },
            should_enter_function: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).should_enter_function(rt::same_bytes(p1), Ptr::new(p2), Ptr::new(p3))
            },
            breakpoint_condition_evaluated: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut DebugDelegate).breakpoint_condition_evaluated(
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

#[cfg(feature = "unittests")]
pub unsafe fn run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(execution_tier: TestExecutionTier) {
    rt::object!(runner = WasmRunner0::<i32>::construct(execution_tier));
    runner.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        11 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        3 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_ADD as u8,
    ]));
    let isolate = runner.isolate();
    let main_fun_wrapper = runner.builder().wrap_code(runner.function_index());
    // Set breakpoint at the first i32_const (offset 1) and second i32_const
    // (offset 3).
    let bp1 = set_breakpoint(runner.cast(), runner.function_index() as i32, 1, 1);
    let bp2 = set_breakpoint(runner.cast(), runner.function_index() as i32, 3, 3);
    let func_offset = runner.builder().get_function_at(runner.function_index() as i32).code.offset() as i32;
    let skipped_module_offset = func_offset.wrapping_add(3);
    rt::scoped!(vector<i32, allocator<i32>>, hit_offsets = vector::<i32, allocator<i32>>::new());
    rt::scoped!(vector<i32, allocator<i32>>, hit_breakpoint_ids = vector::<i32, allocator<i32>>::new());
    rt::object!(
        handler =
            SkipListBreakHandler::construct(isolate, skipped_module_offset, hit_offsets.p(), hit_breakpoint_ids.p())
    );
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let retval = MaybeDirectHandle::from_maybe_handle(Execution::call(
        isolate,
        DirectHandle::from_direct_handle_js_function(main_fun_wrapper),
        global,
        Vector::new(),
    ));
    check_eq!(14, get_int_return_value(retval), c"14 == GetIntReturnValue(retval)");
    // Stepping from offset 1 with offset 3 in the skip list must still pause at
    // the user breakpoint at offset 3 and report both breakpoints as hit.
    rt::scoped!(vector<i32, allocator<i32>>, expected_offsets = vector::from_initializer_list(initializer_list::<i32>::of(&[1, 3])));
    rt::scoped!(vector<i32, allocator<i32>>, expected_bp_ids = vector::from_initializer_list(initializer_list::of(&[bp1.id(), bp2.id()])));
    let _cmp = cmp_eq_impl_3(expected_offsets.p(), hit_offsets.p());
    rt::check!(_cmp, v8_fatal, c"expected_offsets == hit_offsets");
    let _cmp = cmp_eq_impl_3(expected_bp_ids.p(), hit_breakpoint_ids.p());
    rt::check!(_cmp, v8_fatal, c"expected_bp_ids == hit_breakpoint_ids");
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    pub unsafe fn test_body(&self) {
        run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(test_execution_tier::LIFTOFF);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_liftoff_wasm_stepping_with_skip_list_hits_breakpoint_test_test_info()
{
    *WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_WasmSteppingWithSkipListHitsBreakpoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 685)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 685), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 685), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest>::new_wasm_breakpoints_test_run_wasm_liftoff_wasm_stepping_with_skip_list_hits_breakpoint_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    pub base: WasmExecutionTestBase,
}

#[cfg(feature = "unittests")]
rt::derives!(WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest, base: WasmExecutionTestBase);

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    pub unsafe fn test_body(&self) {
        run_wasm_wasm_stepping_with_skip_list_hits_breakpoint(test_execution_tier::TURBOFAN);
    }
}

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_wasm_breakpoints_test_run_wasm_turbofan_wasm_stepping_with_skip_list_hits_breakpoint_test_test_info()
 {
    *WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBreakpointsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_WasmSteppingWithSkipListHitsBreakpoint".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 685)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 685), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-breakpoints-unittest.cc".p(), 685), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>(TestFactoryImpl::<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest>::new_wasm_breakpoints_test_run_wasm_turbofan_wasm_stepping_with_skip_list_hits_breakpoint_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
impl WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_LIFTOFF_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmLiftoffWasmSteppingWithSkipListHitsBreakpointTestVtable {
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub static WASM_BREAKPOINTS_TEST_RUN_WASM_TURBOFAN_WASM_STEPPING_WITH_SKIP_LIST_HITS_BREAKPOINT_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBreakpointsTestRunWasmTurbofanWasmSteppingWithSkipListHitsBreakpointTestVtable {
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
