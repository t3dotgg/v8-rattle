// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-bytecode-graph-builder-unittest.cc

use crate::include::{v8_isolate, v8_object};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest,
    UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest,
    UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test,
    UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test,
    UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test,
    UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorI32Allocator;
use crate::src::api::api::Utils;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_eq, check_ge, check_lt, unreachable};
use crate::src::base::macros::arraysize;
use crate::src::base::strings::sn_print_f;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::AllocationType;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::debug::debug_interface::{BreakReason, DebugDelegate, ExceptionType, set_debug_delegate};
use crate::src::debug::interface_types::Location;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::objects::union::Union;
use crate::src::parsing::token::TokenValue;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_bytecode_graph_builder_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

pub static FUNCTION_NAME: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

pub static COMPARE_OPERATORS: rt::Const<[TokenValue; 8]> = rt::Const::new([
    TokenValue::Eq,
    TokenValue::NotEq,
    TokenValue::EqStrict,
    TokenValue::NotEqStrict,
    TokenValue::LessThan,
    TokenValue::LessThanEq,
    TokenValue::GreaterThan,
    TokenValue::GreaterThanEq,
]);

pub const SMI_MAX: i32 = (1 << 30) - 1;

pub const SMI_MIN: i32 = -(1 << 30);

pub unsafe fn call_function(isolate: *mut Isolate, function: DirectHandle<JSFunction>) -> MaybeHandle<Object> {
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        ConstVector::<DirectHandle<Object>>::new(),
    )
}

pub unsafe fn call_function_with_args_object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Object>,
    args_4: Handle<Object>,
    args_5: Handle<Object>,
) -> MaybeHandle<Object> {
    let mut arguments: [DirectHandle<Object>; 3] = [
        DirectHandle::<Object>::from_handle(args),
        DirectHandle::<Object>::from_handle(args_4),
        DirectHandle::<Object>::from_handle(args_5),
    ];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 3),
    )
}

pub unsafe fn call_function_with_args_isolate(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Object>,
    args_4: Handle<Object>,
) -> MaybeHandle<Object> {
    let mut arguments: [DirectHandle<Object>; 2] =
        [DirectHandle::<Object>::from_handle(args), DirectHandle::<Object>::from_handle(args_4)];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 2),
    )
}

pub unsafe fn call_function_with_args_js_function(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Object>,
) -> MaybeHandle<Object> {
    let mut arguments: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle(args)];
    Execution::call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(function),
        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        ConstVector::<DirectHandle<Object>>::with_data(&raw mut arguments as *const DirectHandle<Object>, 1),
    )
}

pub unsafe fn compile_run(isolate: *mut v8_isolate::Isolate, source: *const i8) -> Local<Value> {
    let context = v8_isolate::Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(&Script::run(Local::<Script>::arrow(&raw const script), context), &raw mut result)
    {
        result
    } else {
        Local::<Value>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableObjectHandle {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableObject_2 {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableObject {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
}

impl BytecodeGraphCallable {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self { vptr: &raw const BYTECODE_GRAPH_CALLABLE_VTABLE.0.0.slots as *const rt::Table, isolate, function }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(this: *mut Self) -> MaybeHandle<Object> {
        call_function((*this).isolate, DirectHandle::<JSFunction>::from_handle((*this).function))
    }
}

impl BytecodeGraphCallableObjectHandle {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const BYTECODE_GRAPH_CALLABLE_OBJECT_HANDLE_VTABLE.0.0.slots as *const rt::Table,
            isolate,
            function,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        call_function_with_args_object(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle((*this).function),
            args,
            args_2,
            args_3,
        )
    }
}

impl BytecodeGraphCallableObject_2 {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const BYTECODE_GRAPH_CALLABLE_OBJECT_OBJECT_VTABLE.0.0.slots as *const rt::Table,
            isolate,
            function,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>, args_2: Handle<Object>) -> MaybeHandle<Object> {
        call_function_with_args_isolate(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle((*this).function),
            args,
            args_2,
        )
    }
}

impl BytecodeGraphCallableObject {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self { vptr: &raw const BYTECODE_GRAPH_CALLABLE_OBJECT_VTABLE.0.0.slots as *const rt::Table, isolate, function }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>) -> MaybeHandle<Object> {
        call_function_with_args_js_function(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle((*this).function),
            args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableVtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallable),
    pub delete: unsafe fn(*mut BytecodeGraphCallable),
}

pub static BYTECODE_GRAPH_CALLABLE_VTABLE: rt::Const<(rt::VTable<BytecodeGraphCallableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGraphCallableVtable {
            destroy: BytecodeGraphCallable::destroy,
            delete: |p0| unsafe {
                BytecodeGraphCallable::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableObjectHandleVtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallableObjectHandle),
    pub delete: unsafe fn(*mut BytecodeGraphCallableObjectHandle),
}

pub static BYTECODE_GRAPH_CALLABLE_OBJECT_HANDLE_VTABLE: rt::Const<(
    rt::VTable<BytecodeGraphCallableObjectHandleVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGraphCallableObjectHandleVtable {
        destroy: BytecodeGraphCallableObjectHandle::destroy,
        delete: |p0| unsafe {
            BytecodeGraphCallableObjectHandle::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableObjectVtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallableObject_2),
    pub delete: unsafe fn(*mut BytecodeGraphCallableObject_2),
}

pub static BYTECODE_GRAPH_CALLABLE_OBJECT_OBJECT_VTABLE: rt::Const<(rt::VTable<BytecodeGraphCallableObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGraphCallableObjectVtable {
            destroy: BytecodeGraphCallableObject_2::destroy,
            delete: |p0| unsafe {
                BytecodeGraphCallableObject_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallableObjectVtable_2 {
    pub destroy: unsafe fn(*mut BytecodeGraphCallableObject),
    pub delete: unsafe fn(*mut BytecodeGraphCallableObject),
}

pub static BYTECODE_GRAPH_CALLABLE_OBJECT_VTABLE: rt::Const<(rt::VTable<BytecodeGraphCallableObjectVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGraphCallableObjectVtable_2 {
            destroy: BytecodeGraphCallableObject::destroy,
            delete: |p0| unsafe {
                BytecodeGraphCallableObject::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub trait New: Sized {
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self;
}

impl New for BytecodeGraphCallable {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        BytecodeGraphCallable::new(isolate, function)
    }
}

impl New for BytecodeGraphCallableObjectHandle {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        BytecodeGraphCallableObjectHandle::new(isolate, function)
    }
}

impl New for BytecodeGraphCallableObject_2 {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        BytecodeGraphCallableObject_2::new(isolate, function)
    }
}

impl New for BytecodeGraphCallableObject {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        BytecodeGraphCallableObject::new(isolate, function)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphTester {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub script: *const i8,
}

impl BytecodeGraphTester {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, script: *const i8) -> Self {
        let this =
            Self { vptr: &raw const BYTECODE_GRAPH_TESTER_VTABLE.0.0.slots as *const rt::Table, isolate, script };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_callable<T: Copy>(ret: *mut T, this: *mut Self, function_name: *const i8)
    where
        T: New,
    {
        *ret = <T as New>::new((*this).isolate, Self::get_function(this, function_name));
    }

    #[inline]
    pub unsafe fn check_throws_return_message(this: *mut Self) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let mut callable = rt::room!(BytecodeGraphCallable);
        Self::get_callable::<BytecodeGraphCallable>(&raw mut callable, this, FUNCTION_NAME.p() as *const i8);
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(BytecodeGraphCallable::call(&raw mut callable));
        check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!TryCatch::message(try_catch).base.base.is_empty(), c"!try_catch.Message().IsEmpty()");
        TryCatch::message(try_catch)
    }

    #[inline]
    pub unsafe fn get_function(this: *mut Self, function_name: *const i8) -> Handle<JSFunction> {
        let v8_isolate = (*this).isolate as *mut v8_isolate::Isolate;
        let context = v8_isolate::Isolate::get_current_context(v8_isolate);
        compile_run(v8_isolate, (*this).script);
        let api_function = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                v8_isolate,
                function_name,
                NewStringType::Normal,
                -1,
            ))),
        )));
        let function = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_handle_function(Local::<Function>::deref(&raw const api_function)),
        );
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_isolate(
            JSFunction::shared(function.arrow().arrow()).arrow(),
            (*this).isolate,
        );
        JSFunction::ensure_feedback_vector(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle(function),
            &raw mut is_compiled_scope,
        );
        check!(
            SharedFunctionInfo::has_bytecode_array(JSFunction::shared(function.arrow().arrow()).arrow()),
            c"function->shared()->HasBytecodeArray()"
        );
        rt::object!(zone = Zone::construct(Isolate::allocator((*this).isolate), c"GetFunction".as_ptr()));
        let shared =
            Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(function.arrow().arrow()), (*this).isolate);
        rt::object!(
            compilation_info = OptimizedCompilationInfo::construct_with_zone(
                zone,
                (*this).isolate,
                shared,
                function,
                CodeKind::TURBOFAN_JS
            )
        );
        let code = DirectHandle::<Code>::from_handle(
            Pipeline::generate_code_for_testing(compilation_info, (*this).isolate).to_handle_checked(),
        );
        JSFunction::update_optimized_code(
            function.arrow().arrow(),
            (*this).isolate,
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        function
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphTesterVtable {
    pub destroy: unsafe fn(*mut BytecodeGraphTester),
    pub delete: unsafe fn(*mut BytecodeGraphTester),
}

pub static BYTECODE_GRAPH_TESTER_VTABLE: rt::Const<(rt::VTable<BytecodeGraphTesterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGraphTesterVtable {
            destroy: BytecodeGraphTester::destroy,
            delete: |p0| unsafe {
                BytecodeGraphTester::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectedSnippet<const N: i32, T, const M: usize> {
    pub code_snippet: *const i8,
    pub return_value_and_parameters: [T; M],
}

pub type ExpectedSnippet0Str = ExpectedSnippet<0, *const i8, 1>;

pub type ExpectedSnippet0Object = ExpectedSnippet<0, Handle<Object>, 1>;

pub type ExpectedSnippet1 = ExpectedSnippet<1, Handle<Object>, 2>;

pub type ExpectedSnippet2 = ExpectedSnippet<2, Handle<Object>, 3>;

pub type ExpectedSnippet3 = ExpectedSnippet<3, Handle<Object>, 4>;

impl<T: Copy> ExpectedSnippet<0, T, 1> {
    #[inline]
    pub unsafe fn return_value(self) -> T { self.return_value_and_parameters[0] }
}

impl<const N: i32, const M: usize> ExpectedSnippet<N, Handle<Object>, M> {
    #[inline]
    pub unsafe fn return_value_2(this: *const Self) -> Handle<Object> { (*this).return_value_and_parameters[0] }

    #[inline]
    pub unsafe fn parameter(this: *const Self, i: i32) -> Handle<Object> {
        check_ge!(i, 0, c"i >= 0");
        check_lt!(i, N, c"i < N");
        *(&raw const (*this).return_value_and_parameters as *const Handle<Object>).offset(1i32.wrapping_add(i) as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl RunBytecodeGraphBuilderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn test_bytecode_graph_builder_named_store(this: *mut Self, shard: usize) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let mut snippets: [ExpectedSnippet1; 8] = [ExpectedSnippet1 { code_snippet: c"return p1.val = 20;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"p1.type = 'int'; return p1.type;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"int".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"p1.name = 'def'; return p1[\"name\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; p1.val = 20; return p1.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10 })".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; return p1.type = 'int';".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"int".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; p1.val = 20; return p1[\"val\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10, name : 'abc'})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"var b = 'abc';\n p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = 'def'; return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; var b = 'def';\n p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc'; p1.name = b; return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({ name : 'abc'})".as_ptr())] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            'next: {
                if i % 2 != shard {
                    break 'next;
                }
                rt::local!(script, array<i8, 3072>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 3072>, 3072>(script),
                    c"function %s(p1) { %s };\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), array::<i8, 3072>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn test_bytecode_graph_builder_keyed_store(this: *mut Self, shard: usize) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet2; 8] = [ExpectedSnippet2 { code_snippet: c"p1[p2] = 20; return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10})".as_ptr()), Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"val".as_ptr()))] }, ExpectedSnippet2 { code_snippet: c"return p1[100] = 'def';".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet2 { code_snippet: c"var b = 100; p1[b] = 'def'; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; p1[p2] = 20; return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10 })".as_ptr()), Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"val".as_ptr()))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; return p1[100] = 20;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 10})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; var b = p2; p1[b] = 'def'; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet2 { code_snippet: c"var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  p1[p2] = 'def'; return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  p1[p2] = 'def'; return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"def".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({ 100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            'next: {
                if i % 2 != shard {
                    break 'next;
                }
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1, p2) { %s };\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet2).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet2::return_value_2((&raw mut snippets as *mut ExpectedSnippet2).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn test_bytecode_graph_builder_globals(this: *mut Self, shard: usize) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 10] = [ExpectedSnippet0Object { code_snippet: c"var global = 321;\n function f() { return global; };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 321))] }, ExpectedSnippet0Object { code_snippet: c"var global = 321;\nfunction f() { global = 123; return global };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 123))] }, ExpectedSnippet0Object { code_snippet: c"var global = function() { return 'abc'};\nfunction f() { return global(); };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var global = 456;\nfunction f() { 'use strict'; return global; };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 456))] }, ExpectedSnippet0Object { code_snippet: c"var global = 987;\nfunction f() { 'use strict'; global = 789; return global };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 789))] }, ExpectedSnippet0Object { code_snippet: c"var global = function() { return 'xyz'};\nfunction f() { 'use strict'; return global(); };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"xyz".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var global = 'abc'; var global_obj = {val:123};\nfunction f() {\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\nreturn global; };\n f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var global = 'abc'; var global_obj = {val:123};\nfunction f() { 'use strict';\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\nglobal = 'xyz'; return global };\n f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"xyz".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"function f() { return typeof(undeclared_var); }\n; f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"undefined".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var defined_var = 10; function f() { return typeof(defined_var); }\n; f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"number".as_ptr()))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            'next: {
                if i % 2 != shard {
                    break 'next;
                }
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn test_jump_with_constants_and_wide_constants(this: *mut Self, shard: usize) {
        let step: i32 = 46;
        let start = 7usize.wrapping_add(17usize.wrapping_mul(shard)) as i32;
        let mut constants = start;
        while constants < 300 {
            {
                rt::object!(filler_os = basic_stringstream::construct());
                // Generate a string that consumes constant pool entries and
                // spread out branch distances in script below.
                for i in 0..constants {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                (filler_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                    as *mut basic_ostream,
                                c"var x_ = 'x_".as_ptr(),
                            ),
                            i,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                let mut filler = rt::room!(basic_string<i8>);
                basic_stringstream::str(&raw mut filler, filler_os);
                let _filler = rt::guard(&raw mut filler);
                rt::object!(script_os = basic_stringstream::construct());
                print_str(
                    print_str(
                        print_str(
                            (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"function ".as_ptr(),
                        ),
                        FUNCTION_NAME.p() as *const i8,
                    ),
                    c"(a) {\n".as_ptr(),
                );
                print_string(
                    print_str(
                        (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"  ".as_ptr(),
                    ),
                    &raw const filler,
                );
                print_str(
                    (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"  for (var i = a; i < 2; i++) {\n".as_ptr(),
                );
                print_string(
                    print_str(
                        (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"  ".as_ptr(),
                    ),
                    &raw const filler,
                );
                print_str(
                    print_string(
                        print_str(
                            (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"    if (i == 0) { ".as_ptr(),
                        ),
                        &raw const filler,
                    ),
                    c"i = 10; continue; }\n".as_ptr(),
                );
                print_str(
                    print_string(
                        print_str(
                            (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"    else if (i == a) { ".as_ptr(),
                        ),
                        &raw const filler,
                    ),
                    c"i = 12; break; }\n".as_ptr(),
                );
                print_str(
                    print_string(
                        print_str(
                            (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"    else { ".as_ptr(),
                        ),
                        &raw const filler,
                    ),
                    c" }\n".as_ptr(),
                );
                print_str(
                    (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"  }\n".as_ptr(),
                );
                print_str(
                    (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"  return i;\n".as_ptr(),
                );
                print_str(
                    (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"}\n".as_ptr(),
                );
                print_str(
                    print_str(
                        (script_os as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        FUNCTION_NAME.p() as *const i8,
                    ),
                    c"(0);\n".as_ptr(),
                );
                let mut script = rt::room!(basic_string<i8>);
                basic_stringstream::str(&raw mut script, script_os);
                let _script = rt::guard(&raw mut script);
                let isolate = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                );
                let factory = Isolate::factory(isolate);
                let mut tester = BytecodeGraphTester::new(isolate, <basic_string<i8>>::c_str(&raw const script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                for a in 0..3i32 {
                    let return_val = DirectHandle::<Object>::from_handle(
                        BytecodeGraphCallableObject::call(
                            &raw mut callable,
                            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                                FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, a),
                            ),
                        )
                        .to_handle_checked(),
                    );
                    check_eq!(
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(return_val.deref_object()).value(),
                        *(TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_RESULTS.p() as *const i32).offset(a as isize),
                        c"Cast<Smi>(*return_val).value() == results[a]"
                    );
                }
            }
            constants += step;
        }
    }
}

pub static TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_RESULTS: rt::Const<[i32; 3]> = rt::Const::new([11, 12, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub setup: unsafe fn(*mut RunBytecodeGraphBuilderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_VTABLE: rt::Const<(rt::VTable<RunBytecodeGraphBuilderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunBytecodeGraphBuilderTestVtable {
            destroy: RunBytecodeGraphBuilderTest::destroy,
            delete: |p0| unsafe {
                RunBytecodeGraphBuilderTest::destroy(p0);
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
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 15] = [
            ExpectedSnippet0Object {
                code_snippet: c"return;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return null;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Null>(
                    FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return true;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<True>(
                    FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return false;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<False>(
                    FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 0;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return +1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return -1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return +127;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 127),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return -128;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -128),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 0.001;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.001),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 3.7e-60;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 3.7e-60),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return -3.7e60;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, -3.7e60),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return '';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        rt::EMPTY.as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 'catfood';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"catfood".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return NaN;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<HeapNumber>(
                    FactoryBase::<Factory>::nan_value(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderReturnStatements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    374,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                374,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_return_statements_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_RETURN_STATEMENTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_RETURN_STATEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderReturnStatementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 5] = [
            ExpectedSnippet0Object {
                code_snippet: c"return 1 + 1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 20 - 30;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 4 * 100;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 400),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 100 / 5;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return 25 % 7;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PRIMITIVE_EXPRESSIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_primitive_expressions_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PRIMITIVE_EXPRESSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderPrimitiveExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                407,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_primitive_expressions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PRIMITIVE_EXPRESSIONS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PRIMITIVE_EXPRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderPrimitiveExpressionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // Integers
        // Doubles
        // Strings
        let mut snippets: [ExpectedSnippet2; 11] = [
            ExpectedSnippet2 {
                code_snippet: c"return p1 + p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -70),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -73),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 + p2 + 3;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1139044),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 300),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1138741),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 - p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1100),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1000),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -100),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 * p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -100000),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1000),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -100),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 / p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -10),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1000),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -100),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 % p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 5),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 373),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 16),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 + p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        9.999,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        3.333,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        6.666,
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 - p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        -3.333,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        3.333,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        6.666,
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 * p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        3.333 * 6.666,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        3.333,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        6.666,
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 / p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        2.25,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        9.0,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        4.0,
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p1 + p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"abcdef".as_ptr(),
                    )),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"abc".as_ptr(),
                    )),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"def".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1, p2) { %s }\n%s(0, 0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet2).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject_2);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject_2>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject_2::call(
                        &raw mut callable,
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 0),
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 1),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet2::return_value_2((&raw mut snippets as *mut ExpectedSnippet2).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TWO_PARAMETER_TESTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_two_parameter_tests_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TWO_PARAMETER_TESTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTwoParameterTests".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    431,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                431,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                431,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_two_parameter_tests_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TWO_PARAMETER_TESTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TWO_PARAMETER_TESTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTwoParameterTestsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 6] = [ExpectedSnippet1 { code_snippet: c"return p1.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"return p1[\"name\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; return p1.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10 })".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; return p1[\"val\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10, name : 'abc'})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"var b;\n b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet1 { code_snippet: c"'use strict'; var b;\n b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name; return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({ name : 'abc'})".as_ptr())] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_named_load_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderNamedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    486,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                486,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_named_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet2; 8] = [ExpectedSnippet2 { code_snippet: c"return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10})".as_ptr()), Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"val".as_ptr()))] }, ExpectedSnippet2 { code_snippet: c"return p1[100];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet2 { code_snippet: c"var b = 100; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({val : 10 })".as_ptr()), Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"val".as_ptr()))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; return p1[100];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 10})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; var b = p2; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet2 { code_snippet: c"var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet2 { code_snippet: c"'use strict'; var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2]; return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr())), WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"({ 100 : 'abc'})".as_ptr()), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1, p2) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet2).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject_2);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject_2>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject_2::call(
                        &raw mut callable,
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 0),
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 1),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet2::return_value_2((&raw mut snippets as *mut ExpectedSnippet2).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_keyed_load_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderKeyedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    518,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                518,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                518,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_keyed_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_bytecode_graph_builder_named_store(
            this as *mut RunBytecodeGraphBuilderTest,
            0,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE_0_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_named_store_0_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderNamedStore_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    564,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_named_store_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_bytecode_graph_builder_named_store(
            this as *mut RunBytecodeGraphBuilderTest,
            1,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_named_store_1_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderNamedStore_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    564,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_named_store_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NAMED_STORE1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNamedStore1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_bytecode_graph_builder_keyed_store(
            this as *mut RunBytecodeGraphBuilderTest,
            0,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE_0_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_keyed_store_0_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderKeyedStore_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_keyed_store_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_bytecode_graph_builder_keyed_store(
            this as *mut RunBytecodeGraphBuilderTest,
            1,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_keyed_store_1_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderKeyedStore_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_keyed_store_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_KEYED_STORE1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderKeyedStore1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 3] = [
            ExpectedSnippet1 {
                code_snippet: c"return p1.func();".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 25),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({func() { return 25; }})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1.func('abc');".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"abc".as_ptr(),
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({func(a) { return a; }})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1.func(1, 2, 3, 4, 5, 6, 7, 8);".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 36),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({func(a, b, c, d, e, f, g, h) {\n  return a + b + c + d + e + f + g + h;}})".as_ptr(),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1) { %s };\n%s({func() {}});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PROPERTY_CALL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_property_call_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PROPERTY_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderPropertyCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    568,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                568,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_property_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PROPERTY_CALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_PROPERTY_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderPropertyCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 3] = [ExpectedSnippet0Object { code_snippet: c"function counter() { this.count = 20; }\nfunction f() {\n  var c = new counter();\n  return c.count;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20))] }, ExpectedSnippet0Object { code_snippet: c"function counter(arg0) { this.count = 17; this.x = arg0; }\nfunction f() {\n  var c = new counter(6);\n  return c.count + c.x;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 23))] }, ExpectedSnippet0Object { code_snippet: c"function counter(arg0, arg1) {\n  this.count = 17; this.x = arg0; this.y = arg1;\n}\nfunction f() {\n  var c = new counter(3, 5);\n  return c.count + c.x + c.y;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 25))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_call_new_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_NEW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCallNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    596,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                596,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                596,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_call_new_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_NEW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 3] = [ExpectedSnippet0Object { code_snippet: c"function f() {\n  function counter() { this.count = 20; }\n  var c = new counter();\n  return c.count;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20))] }, ExpectedSnippet0Object { code_snippet: c"function f() {\n  function counter(arg0) { this.count = 17; this.x = arg0; }\n  var c = new counter(6);\n  return c.count + c.x;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 23))] }, ExpectedSnippet0Object { code_snippet: c"function f() {\n  function counter(arg0, arg1) {\n    this.count = 17; this.x = arg0; this.y = arg1;\n  }\n  var c = new counter(3, 5);\n  return c.count + c.x + c.y;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 25))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_CLOSURE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_create_closure_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_CLOSURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCreateClosure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    631,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                631,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_create_closure_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_CLOSURE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_CLOSURE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateClosureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 3] = [
            ExpectedSnippet1 {
                code_snippet: c"function f(arg0) { return %MaxSmi(); }\nf()".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(
                            factory as *mut FactoryBase<Factory>,
                            Smi::MAX_VALUE,
                        ),
                    ),
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"function f(arg0) { return %IsArray(arg0) }\nf(undefined)".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"[1, 2, 3]".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"function f(arg0) { return %Add(arg0, 2) }\nf(1)".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 5),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                );
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_RUNTIME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_call_runtime_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_RUNTIME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCallRuntime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    666,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                666,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                666,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_call_runtime_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_RUNTIME_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_RUNTIME_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallRuntimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_bytecode_graph_builder_globals(this as *mut RunBytecodeGraphBuilderTest, 0);
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_globals_0_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderGlobals_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    688,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_globals_0_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_bytecode_graph_builder_globals(this as *mut RunBytecodeGraphBuilderTest, 1);
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_globals_1_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderGlobals_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    688,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_globals_1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_GLOBALS1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderGlobals1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(mythria): tests for ToObject. Needs for_in.
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_to_object_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderToObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    690,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                690,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                690,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_to_object_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderToObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 8] = [
            ExpectedSnippet0Object {
                code_snippet: c"var a = 'val'; var obj = {[a] : 10}; return obj.val;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var a = 20; var obj = {[a] : 10}; return obj['20'];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var a = 20; var obj = {[a] : 10}; return obj[20];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var a = {val:23}; var obj = {[a] : 10}; return obj[a];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var a = {val:23}; var obj = {[a] : 10}; return obj['[object Object]'];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var a = {toString : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var a = {valueOf : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet:
                    c"var a = {[Symbol.toPrimitive] : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;"
                        .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_to_name_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderToName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    694,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                694,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                694,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_to_name_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_NAME_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TO_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderToNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 6] = [
            ExpectedSnippet1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"abc".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOGICAL_NOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_logical_not_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOGICAL_NOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderLogicalNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    735,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                735,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_logical_not_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOGICAL_NOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOGICAL_NOT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLogicalNotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 5] = [
            ExpectedSnippet1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"object".as_ptr(),
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"undefined".as_ptr(),
                    )),
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"number".as_ptr(),
                    )),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"boolean".as_ptr(),
                    )),
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"string".as_ptr(),
                    )),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"abc".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TYPE_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_type_of_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TYPE_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTypeOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                761,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_type_of_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TYPE_OF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TYPE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTypeOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 11] =
            [
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'number';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                            FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.1),
                        ),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'string';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                            FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.1),
                        ),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'string';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::make_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"string".as_ptr(),
                        )),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'string';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'undefined';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'object';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'object';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        WithInternalIsolateMixinTestWithContext::run_js(
                            this as *mut WithInternalIsolateMixinTestWithContext,
                            c"({val : 10})".as_ptr(),
                        ),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'function';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        WithInternalIsolateMixinTestWithContext::run_js(
                            this as *mut WithInternalIsolateMixinTestWithContext,
                            c"({val : 10})".as_ptr(),
                        ),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'symbol';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Symbol>(Factory::new_symbol(factory, AllocationType::Old)),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'symbol';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::make_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"string".as_ptr(),
                        )),
                    ],
                },
                ExpectedSnippet1 {
                    code_snippet: c"return typeof p1 === 'other';".as_ptr(),
                    return_value_and_parameters: [
                        Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            factory as *mut FactoryBase<Factory>,
                        )),
                        Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                            FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.1),
                        ),
                    ],
                },
            ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TYPE_OF_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_compare_type_of_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TYPE_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCompareTypeOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    788,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                788,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                788,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_compare_type_of_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TYPE_OF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TYPE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTypeOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 14] = [
            ExpectedSnippet1 {
                code_snippet: c"return ++p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 11),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1++;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1++ + 10;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        15.23,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        5.23,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return 20 + ++p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        27.23,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        6.23,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return --p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        9.8,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        10.8,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1--;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        10.8,
                    )),
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                        factory as *mut FactoryBase<Factory>,
                        10.8,
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1-- + 10;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return 20 + --p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 29),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1.val--;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return ++p1['val'];".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 11),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return ++p1[1];".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 11),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({1 : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c" function inner() { return p1 } return --p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 9),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c" function inner() { return p1 } return p1--;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return ++p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::nan_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"String".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COUNT_OPERATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_count_operation_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COUNT_OPERATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCountOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    830,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                830,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                830,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_count_operation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COUNT_OPERATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COUNT_OPERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCountOperationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 6] = [
            ExpectedSnippet1 {
                code_snippet: c"return delete p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"delete p1.val; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"delete p1.name; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10, name:'abc'})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"'use strict'; return delete p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"'use strict'; delete p1.val; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"'use strict'; delete p1.name; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10, name:'abc'})".as_ptr(),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_delete_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    876,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                876,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                876,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_delete_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 10] = [ExpectedSnippet0Object { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {return delete obj;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"function f() {return delete this;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {return delete obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {'use strict'; return delete obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {delete obj.val; return obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {'use strict'; delete obj.val; return obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"var obj = {1 : 10, 2 : 20};function f() { return delete obj[1]; };".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"var obj = {1 : 10, 2 : 20};function f() { 'use strict';  return delete obj[1];};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"obj = {1 : 10, 2 : 20};function f() { delete obj[1]; return obj[2];};".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20))] }, ExpectedSnippet0Object { code_snippet: c"function f() {  var obj = {1 : 10, 2 : 20};  function inner() { return obj[1]; };  return delete obj[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s %s({});".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_GLOBAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_delete_global_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderDeleteGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    907,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                907,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                907,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_delete_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_GLOBAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // TODO(mythria): Add more tests when we have support for LdaLookupSlot.
        let function_prologue: *const i8 =
            c"var f;var x = 1;y = 10;var obj = {val:10};var z = 30;function f1() {  var z = 20;  eval(\"function t() {"
                .as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t; t();\");}f1();".as_ptr();
        let mut snippets: [ExpectedSnippet0Object; 2] = [
            ExpectedSnippet0Object {
                code_snippet: c"return delete y;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<True>(
                    FactoryBase::<Factory>::true_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return delete z;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<False>(
                    FactoryBase::<Factory>::false_value(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        function_prologue,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        function_epilogue
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_delete_lookup_slot_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_LOOKUP_SLOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderDeleteLookupSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    957,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                957,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_delete_lookup_slot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_LOOKUP_SLOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DELETE_LOOKUP_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDeleteLookupSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let function_prologue: *const i8 = c"var f;var x = 12;y = 10;var obj = {val:3.1414};var z = 30;function f1() {  var z = 20;  eval(\"function t() {".as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t; t();\");}f1();".as_ptr();
        let mut snippets: [ExpectedSnippet0Object; 6] = [
            ExpectedSnippet0Object {
                code_snippet: c"return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 12.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return obj.val;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 3.1414),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return typeof x;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"number".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return typeof dummy;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"undefined".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"x = 23; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 23.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; obj.val = 23.456; return obj.val;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 23.456),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        function_prologue,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        function_epilogue
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_slot_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderLookupSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    993,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                993,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                993,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_slot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // Testing with eval called in the current context.
        let inner_eval_prologue: *const i8 = c"var x = 0; function inner() {".as_ptr();
        let inner_eval_epilogue: *const i8 = c"}; return inner();".as_ptr();
        let mut inner_eval_snippets: [ExpectedSnippet0Object; 3] = [
            ExpectedSnippet0Object {
                code_snippet: c"eval(''); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(inner_eval_snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        inner_eval_prologue,
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        inner_eval_epilogue,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet0Object).add(i))
                            .return_value()
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *inner_eval_snippets[i].return_value())"
                );
            }
            i += 1;
        }
        // Testing with eval called in a parent context.
        let outer_eval_prologue: *const i8 = rt::EMPTY.as_ptr();
        let outer_eval_epilogue: *const i8 = c"function inner() { return x; }; return inner();".as_ptr();
        let mut outer_eval_snippets: [ExpectedSnippet0Object; 3] = [
            ExpectedSnippet0Object {
                code_snippet: c"var x = 0; eval('');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; var x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(outer_eval_snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        outer_eval_prologue,
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        outer_eval_epilogue,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet0Object).add(i))
                            .return_value()
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *outer_eval_snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_CONTEXT_SLOT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_context_slot_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_CONTEXT_SLOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderLookupContextSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1032,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1032,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1032,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_context_slot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_CONTEXT_SLOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_CONTEXT_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupContextSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // Testing with eval called in the current context.
        let inner_eval_prologue: *const i8 = c"x = 0; function inner() {".as_ptr();
        let inner_eval_epilogue: *const i8 = c"}; return inner();".as_ptr();
        let mut inner_eval_snippets: [ExpectedSnippet0Object; 3] = [
            ExpectedSnippet0Object {
                code_snippet: c"eval(''); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(inner_eval_snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        inner_eval_prologue,
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        inner_eval_epilogue,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet0Object).add(i))
                            .return_value()
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *inner_eval_snippets[i].return_value())"
                );
            }
            i += 1;
        }
        // Testing with eval called in a parent context.
        let outer_eval_prologue: *const i8 = rt::EMPTY.as_ptr();
        let outer_eval_epilogue: *const i8 = c"function inner() { return x; }; return inner();".as_ptr();
        let mut outer_eval_snippets: [ExpectedSnippet0Object; 3] = [
            ExpectedSnippet0Object {
                code_snippet: c"x = 0; eval('');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(outer_eval_snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        outer_eval_prologue,
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        outer_eval_epilogue,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet0Object).add(i))
                            .return_value()
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *outer_eval_snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_GLOBAL_SLOT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_global_slot_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_GLOBAL_SLOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderLookupGlobalSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1083,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1083,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1083,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_global_slot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_GLOBAL_SLOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_GLOBAL_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupGlobalSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let function_prologue: *const i8 = c"var f;var x = 12;y = 10;var obj = {val:3.1414};var z = 30;function f1() {  var z = 20;  eval(\"function t() {".as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t; t();\");}f1();".as_ptr();
        let mut snippets: [ExpectedSnippet0Object; 4] = [ExpectedSnippet0Object { code_snippet: c"var y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 12.0))] }, ExpectedSnippet0Object { code_snippet: c"var y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return typeof x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"number".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return x = 23;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 23.0))] }, ExpectedSnippet0Object { code_snippet: c"'use strict';y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return obj.val = 23.456;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 23.456))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 3072>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 3072>, 3072>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        function_prologue,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        function_epilogue
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 3072>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_WIDE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_slot_wide_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_WIDE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderLookupSlotWide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1134,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1134,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1134,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_lookup_slot_wide_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_WIDE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOOKUP_SLOT_WIDE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLookupSlotWideTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 3] = [
            ExpectedSnippet0Object {
                code_snippet: c"g = function(){ return 2 }; eval(''); return g();".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(2),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"g = function(){ return 2 }; eval('g = function() {return 3}');\nreturn g();".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(3),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet:
                    c"g = { x: function(){ return this.y }, y: 20 };\neval('g = { x: g.x, y: 30 }');\nreturn g.x();"
                        .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(30),
                    isolate,
                ))],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_LOOKUP_SLOT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_call_lookup_slot_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_LOOKUP_SLOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCallLookupSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1174,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1174,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1174,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_call_lookup_slot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_LOOKUP_SLOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CALL_LOOKUP_SLOT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCallLookupSlotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 16] = [
            ExpectedSnippet0Object {
                code_snippet: c"return eval('1;');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(1),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return eval('100 * 20;');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(2000),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; return eval('x + 20;');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(30),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; eval('x = 33;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(33),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; var x = 20; var z = 0;\neval('var x = 33; z = x;'); return x + z;"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(53),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"eval('var x = 33;'); eval('var y = x + 20'); return x + y;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(86),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 1; eval('for(i = 0; i < 10; i++) x = x + 1;'); return x".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(11),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; eval('var x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(20),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 1; eval('\"use strict\"; var x = 2;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(1),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; var x = 1; eval('var x = 2;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(1),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; eval('x + 20;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"number".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"eval('var y = 10;'); return typeof unallocated;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"undefined".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; eval('var y = 10;'); return typeof unallocated;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"undefined".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"eval('var x = 10;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"number".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = {}; eval('var x = 10;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"number".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet0Object {
                code_snippet: c"'use strict'; var x = {}; eval('var x = 10;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"object".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_eval_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1200,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1200,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1200,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_eval_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet1; 3] = [
            ExpectedSnippet1 {
                code_snippet: c"var x = 10; return eval('x + p1;');".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(30), isolate)),
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(20), isolate)),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"var x = 10; eval('p1 = x;'); return p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(10), isolate)),
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(20), isolate)),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"var a = 10;function inner() { return eval('a + p1;');}return inner();".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(30), isolate)),
                    Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(20), isolate)),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_PARAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_eval_params_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_PARAMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderEvalParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1246,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1246,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1246,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_eval_params_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_PARAMS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalParamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 2] = [ExpectedSnippet0Object { code_snippet: c"function add_global() { eval('function f() { z = 33; }; f()'); };function f() { add_global(); return z; }; f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(33), isolate))] }, ExpectedSnippet0Object { code_snippet: c"function add_global() {\n eval('\"use strict\"; function f() { y = 33; };      try { f() } catch(e) {}');\n}\nfunction f() { add_global(); return typeof y; } f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"undefined".as_ptr()))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_eval_global_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderEvalGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1272,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1272,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1272,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_eval_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_GLOBAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_EVAL_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderEvalGlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_compare_result(
    isolate: *mut Isolate,
    opcode: TokenValue,
    lhs_value: DirectHandle<Object>,
    rhs_value: DirectHandle<Object>,
) -> bool {
    match opcode {
        TokenValue::Eq => Maybe::<bool>::from_just_mut(&mut Object::equals(isolate, lhs_value, rhs_value)),
        TokenValue::NotEq => !Maybe::<bool>::from_just_mut(&mut Object::equals(isolate, lhs_value, rhs_value)),
        TokenValue::EqStrict => Object::strict_equals(lhs_value.deref_object(), rhs_value.deref_object()),
        TokenValue::NotEqStrict => !Object::strict_equals(lhs_value.deref_object(), rhs_value.deref_object()),
        TokenValue::LessThan => Maybe::<bool>::from_just_mut(&mut Object::less_than(isolate, lhs_value, rhs_value)),
        TokenValue::LessThanEq => {
            Maybe::<bool>::from_just_mut(&mut Object::less_than_or_equal(isolate, lhs_value, rhs_value))
        }
        TokenValue::GreaterThan => {
            Maybe::<bool>::from_just_mut(&mut Object::greater_than(isolate, lhs_value, rhs_value))
        }
        TokenValue::GreaterThanEq => {
            Maybe::<bool>::from_just_mut(&mut Object::greater_than_or_equal(isolate, lhs_value, rhs_value))
        }
        _ => unreachable!(),
    }
}

pub unsafe fn get_code_snippet(opcode: TokenValue) -> *const i8 {
    match opcode {
        TokenValue::Eq => c"return p1 == p2;".as_ptr(),
        TokenValue::NotEq => c"return p1 != p2;".as_ptr(),
        TokenValue::EqStrict => c"return p1 === p2;".as_ptr(),
        TokenValue::NotEqStrict => c"return p1 !== p2;".as_ptr(),
        TokenValue::LessThan => c"return p1 < p2;".as_ptr(),
        TokenValue::LessThanEq => c"return p1 <= p2;".as_ptr(),
        TokenValue::GreaterThan => c"return p1 > p2;".as_ptr(),
        TokenValue::GreaterThanEq => c"return p1 >= p2;".as_ptr(),
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut lhs_values: [Handle<Object>; 5] = [
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                10,
            )),
            Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                factory as *mut FactoryBase<Factory>,
                3.45,
            )),
            Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"abc".as_ptr(),
            )),
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                SMI_MAX,
            )),
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                SMI_MIN,
            )),
        ];
        let mut rhs_values: [Handle<Object>; 7] = [
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                10,
            )),
            Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"10".as_ptr(),
            )),
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                20,
            )),
            Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"abc".as_ptr(),
            )),
            Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                factory as *mut FactoryBase<Factory>,
                3.45,
            )),
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                SMI_MAX,
            )),
            Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(
                factory as *mut FactoryBase<Factory>,
                SMI_MIN,
            )),
        ];
        let mut i: usize = 0;
        while i < rt::len(COMPARE_OPERATORS.p()) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1, p2) { %s }\n%s({}, {});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        get_code_snippet(*(COMPARE_OPERATORS.p() as *const TokenValue).add(i)),
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject_2);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject_2>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let mut j: usize = 0;
                while j < arraysize!(lhs_values) {
                    let mut k: usize = 0;
                    while k < arraysize!(rhs_values) {
                        let return_value = DirectHandle::<Object>::from_handle(
                            BytecodeGraphCallableObject_2::call(
                                &raw mut callable,
                                *(&raw mut lhs_values as *mut Handle<Object>).add(j),
                                *(&raw mut rhs_values as *mut Handle<Object>).add(k),
                            )
                            .to_handle_checked(),
                        );
                        let result = get_compare_result(
                            isolate,
                            *(COMPARE_OPERATORS.p() as *const TokenValue).add(i),
                            DirectHandle::<Object>::from_handle(*(&raw mut lhs_values as *mut Handle<Object>).add(j)),
                            DirectHandle::<Object>::from_handle(*(&raw mut rhs_values as *mut Handle<Object>).add(k)),
                        );
                        check!(
                            Object::same_value(
                                return_value.deref_object(),
                                TaggedObject::from_tagged_impl(
                                    FactoryBase::<Factory>::to_boolean(factory as *mut FactoryBase<Factory>, result)
                                        .deref()
                                        .base
                                        .base
                                )
                            ),
                            c"Object::SameValue(*return_value, *factory->ToBoolean(result))"
                        );
                        k += 1;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_compare_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1344,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1344,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1344,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_compare_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_COMPARE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCompareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet2; 8] = [
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"val".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"[]".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"length".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"[]".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"toString".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"toString".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"abc".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({10 : 'val'})".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({10 : 'val'})".as_ptr(),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1, p2) { %s }\n%s({}, {});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet2).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject_2);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject_2>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject_2::call(
                        &raw mut callable,
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 0),
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 1),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet2::return_value_2((&raw mut snippets as *mut ExpectedSnippet2).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_IN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_test_in_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_IN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTestIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1377,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1377,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1377,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_test_in_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_IN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_IN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 3] = [
            ExpectedSnippet1 {
                code_snippet: c"return p1 instanceof Object;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    WithInternalIsolateMixinTestWithContext::run_js(
                        this as *mut WithInternalIsolateMixinTestWithContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return p1 instanceof String;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::make_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"string".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"var cons = function() {};var obj = new cons();return obj instanceof cons;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_INSTANCE_OF_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_test_instance_of_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_INSTANCE_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTestInstanceOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1417,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1417,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1417,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_test_instance_of_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_INSTANCE_OF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TEST_INSTANCE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTestInstanceOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 4] = [ExpectedSnippet0Object { code_snippet: c"var a = 1; try { a = 2 } catch(e) { a = 3 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(2), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a; try { undef.x } catch(e) { a = 2 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(2), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a; try { throw 1 } catch(e) { a = e + 2 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(3), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a; try { throw 1 } catch(e) { a = e + 2 };       try { throw a } catch(e) { a = e + 3 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(6), isolate))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_try_catch_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_CATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTryCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1445,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1445,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1445,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_try_catch_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_CATCH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 6] = [ExpectedSnippet0Object { code_snippet: c"var a = 1; try { a = a + 1; } finally { a = a + 2; }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(4), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a = 1; try { a = 2; return 23; } finally { a = 3 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(23), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a = 1; try { a = 2; throw 23; } finally { return a; };".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(2), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; break; } finally { a = 3; }} return a + i;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(13), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; continue; } finally { a = 3; }} return a + i;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(23), isolate))] }, ExpectedSnippet0Object { code_snippet: c"var a = 1; try { a = 2;  try { a = 3; throw 23; } finally { a = 4; }} catch(e) { a = a + e; } return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(27), isolate))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_try_finally1_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTryFinally1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1472,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1472,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1472,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_try_finally1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Str; 2] = [
            ExpectedSnippet0Str {
                code_snippet: c"var a = 1; try { a = 2; throw 23; } finally { a = 3 }; return a;".as_ptr(),
                return_value_and_parameters: [c"Uncaught 23".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"var a = 1; try { a = 2; throw 23; } finally { throw 42; };".as_ptr(),
                return_value_and_parameters: [c"Uncaught 42".as_ptr()],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Str).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let message = Message::get(Local::<Message>::arrow(&BytecodeGraphTester::check_throws_return_message(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    (*(&raw mut snippets as *mut ExpectedSnippet0Str).add(i)).return_value(),
                );
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<String>::arrow(&raw const message) as *const Value,
                        v8_isolate::Isolate::get_current_context(
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                            )
                        ),
                        Local::<Value>::from_local(expected_string)
                    )),
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_try_finally2_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderTryFinally2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1508,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1508,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1508,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_try_finally2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_TRY_FINALLY2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2TestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderTryFinally2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        // TODO(mythria): Add more tests when real try-catch and deoptimization
        // information are supported.
        let mut snippets: [ExpectedSnippet0Str; 5] = [
            ExpectedSnippet0Str {
                code_snippet: c"throw undefined;".as_ptr(),
                return_value_and_parameters: [c"Uncaught undefined".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"throw 1;".as_ptr(),
                return_value_and_parameters: [c"Uncaught 1".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"throw 'Error';".as_ptr(),
                return_value_and_parameters: [c"Uncaught Error".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"throw 'Error1'; throw 'Error2'".as_ptr(),
                return_value_and_parameters: [c"Uncaught Error1".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"var a = true; if (a) { throw 'Error'; }".as_ptr(),
                return_value_and_parameters: [c"Uncaught Error".as_ptr()],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Str).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let message = Message::get(Local::<Message>::arrow(&BytecodeGraphTester::check_throws_return_message(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    (*(&raw mut snippets as *mut ExpectedSnippet0Str).add(i)).return_value(),
                );
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<String>::arrow(&raw const message) as *const Value,
                        v8_isolate::Isolate::get_current_context(
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                            )
                        ),
                        Local::<Value>::from_local(expected_string)
                    )),
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_throw_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1532,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1532,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1532,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 3] = [ExpectedSnippet0Object { code_snippet: c"var x = 'outer';function f() { 'use strict'; {   let x = 'inner';   (function() {x}); }return(x);}f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"outer".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var x = 'outer';function f() { 'use strict'; {   let x = 'inner ';   var innerFunc = function() {return x}; }return(innerFunc() + x);}f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"inner outer".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var x = 'outer';function f() { 'use strict'; {   let x = 'inner ';   var innerFunc = function() {return x;};   {     let x = 'innermost ';     var innerMostFunc = function() {return x + innerFunc();};   }   x = 'inner_changed '; } return(innerMostFunc() + x);}f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"innermost inner_changed outer".as_ptr()))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s".as_ptr(),
                    rt::va!((*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    c"f".as_ptr(),
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_context_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1559,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1559,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1559,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_context_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONTEXT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 4] = [ExpectedSnippet1 { code_snippet: c"function Outer() {  var outerVar = 2;  function Inner(innerArg) {    this.innerFunc = function () {     return outerVar * innerArg;    };  };  this.getInnerFunc = function GetInner() {     return new Inner(3).innerFunc;   }}var f = new Outer().getInnerFunc();f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 6)), Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet1 { code_snippet: c"function Outer() {  var outerVar = 2;  function Inner(innerArg) {    this.innerFunc = function () {     outerVar = innerArg; return outerVar;    };  };  this.getInnerFunc = function GetInner() {     return new Inner(10).innerFunc;   }}var f = new Outer().getInnerFunc();f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet1 { code_snippet: c"function testOuter(outerArg) { this.testinnerFunc = function testInner(innerArg) {   return innerArg + outerArg; }}var f = new testOuter(10).testinnerFunc;f(0);".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 14)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4))] }, ExpectedSnippet1 { code_snippet: c"function testOuter(outerArg) { var outerVar = outerArg * 2; this.testinnerFunc = function testInner(innerArg) {   outerVar = outerVar + innerArg; return outerVar; }}var f = new testOuter(10).testinnerFunc;f(0);".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 24)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s".as_ptr(),
                    rt::va!((*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    c"f".as_ptr(),
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOAD_CONTEXT_NO_CELL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_load_context_no_cell_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOAD_CONTEXT_NO_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderLoadContextNoCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1614,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1614,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1614,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_load_context_no_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOAD_CONTEXT_NO_CELL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_LOAD_CONTEXT_NO_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderLoadContextNoCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 6] = [
            ExpectedSnippet0Object {
                code_snippet: c"function f() {return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"function f(a) {return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"function f() {'use strict'; return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"function f(a) {'use strict'; return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"function f(...restArgs) {return restArgs[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"function f(a, ...restArgs) {return restArgs[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s\n%s();".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_NO_PARAMETERS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_create_arguments_no_parameters_test_test_info()
 {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_NO_PARAMETERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCreateArgumentsNoParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1678,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1678,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1678,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest,
                    >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_create_arguments_no_parameters_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_NO_PARAMETERS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_NO_PARAMETERS_TEST_VTABLE:
    rt::Const<(rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTestVtable {
            destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest::destroy,
            delete: |p0| unsafe {
                RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsNoParametersTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet3; 7] = [ExpectedSnippet3 { code_snippet: c"function f(a, b, c) {return arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, c) {return arguments[3];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, c) { b = c; return arguments[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, c) {'use strict'; return arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, c) {'use strict'; return arguments[3];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, c) {'use strict'; b = c; return arguments[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function inline_func(a, b) { return arguments[0] }function f(a, b, c) {return inline_func(b, c) + arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 30))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s\n%s();".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet3).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObjectHandle);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObjectHandle>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObjectHandle::call(
                        &raw mut callable,
                        ExpectedSnippet3::parameter((&raw mut snippets as *mut ExpectedSnippet3).add(i), 0),
                        ExpectedSnippet3::parameter((&raw mut snippets as *mut ExpectedSnippet3).add(i), 1),
                        ExpectedSnippet3::parameter((&raw mut snippets as *mut ExpectedSnippet3).add(i), 2),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet3::return_value_2((&raw mut snippets as *mut ExpectedSnippet3).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_create_arguments_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCreateArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1707,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1707,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1707,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_create_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet3; 6] = [ExpectedSnippet3 { code_snippet: c"function f(...restArgs) {return restArgs[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, ...restArgs) {return restArgs[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, b, ...restArgs) {return arguments[2];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, ...restArgs) { return restArgs[2];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function f(a, ...restArgs) { return arguments[0] + restArgs[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet3 { code_snippet: c"function inline_func(a, ...restArgs) { return restArgs[0] }function f(a, b, c) {return inline_func(b, c) + arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 31)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 30))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s\n%s();".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet3).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObjectHandle);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObjectHandle>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObjectHandle::call(
                        &raw mut callable,
                        ExpectedSnippet3::parameter((&raw mut snippets as *mut ExpectedSnippet3).add(i), 0),
                        ExpectedSnippet3::parameter((&raw mut snippets as *mut ExpectedSnippet3).add(i), 1),
                        ExpectedSnippet3::parameter((&raw mut snippets as *mut ExpectedSnippet3).add(i), 2),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet3::return_value_2((&raw mut snippets as *mut ExpectedSnippet3).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_REST_ARGUMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_create_rest_arguments_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_REST_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderCreateRestArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1752,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1752,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1752,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_create_rest_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_REST_ARGUMENTS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CREATE_REST_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderCreateRestArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 7] = [ExpectedSnippet0Object { code_snippet: c"return /abd/.exec('cccabbdd');".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"return /ab+d/.exec('cccabbdd')[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abbd".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;return /ab+d/.exec('cccabbdd')[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abbd".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"return /ab+d/.exec('cccabbdd')[1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"return /AbC/i.exec('ssaBC')[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"aBC".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"return 'ssaBC'.match(/AbC/i)[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"aBC".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"return 'ssaBCtAbC'.match(/(AbC)/gi)[1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"AbC".as_ptr()))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 4096>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 4096>, 4096>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 4096>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_REGEXP_LITERALS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_regexp_literals_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_REGEXP_LITERALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderRegExpLiterals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1794,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1794,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1794,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_regexp_literals_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_REGEXP_LITERALS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_REGEXP_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderRegExpLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 10] = [ExpectedSnippet0Object { code_snippet: c"return [][0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet0Object { code_snippet: c"return [1, 3, 2][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet0Object { code_snippet: c"var a;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;return [1, 3, 2][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet0Object { code_snippet: c"return ['a', 'b', 'c'][2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"c".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var a = 100; return [a, a++, a + 2, a + 3][2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 103))] }, ExpectedSnippet0Object { code_snippet: c"var a = 100; return [a, ++a, a + 2, a + 3][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 101))] }, ExpectedSnippet0Object { code_snippet: c"var a = 9.2;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;return [a, ++a, a + 2, a + 3][2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 12.34))] }, ExpectedSnippet0Object { code_snippet: c"return [[1, 2, 3], ['a', 'b', 'c']][1][0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"a".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var t = 't'; return [[t, t + 'est'], [1 + t]][0][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"test".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"var t = 't'; return [[t, t + 'est'], [1 + t]][1][0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1t".as_ptr()))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 4096>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 4096>, 4096>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 4096>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ARRAY_LITERALS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_array_literals_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ARRAY_LITERALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderArrayLiterals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1822,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1822,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1822,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_array_literals_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ARRAY_LITERALS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ARRAY_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderArrayLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 18] = [
            ExpectedSnippet0Object { code_snippet: c"return { }.name;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))] },
            ExpectedSnippet0Object { code_snippet: c"return { name: 'string', val: 9.2 }.name;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"string".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"var a;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\nreturn { name: 'string', val: 9.2 }.name;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"string".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"return { name: 'string', val: 9.2 }['name'];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"string".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 15; return { name: 'string', val: a }.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 15))] },
            ExpectedSnippet0Object { code_snippet: c"var a;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;return { name: 'string', val: a }.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(factory as *mut FactoryBase<Factory>, 1.23))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 15; var b = 'val'; return { name: 'string', val: a }[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 15))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 5; return { val: a, val: a + 1 }.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 6))] },
            ExpectedSnippet0Object { code_snippet: c"return { func: function() { return 'test' } }.func();".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"test".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"return { func(a) { return a + 'st'; } }.func('te');".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"test".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"return { get a() { return 22; } }.a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 22))] },
            ExpectedSnippet0Object { code_snippet: c"var a = { get b() { return this.x + 't'; },\n          set b(val) { this.x = val + 's' } };\na.b = 'te';\nreturn a.b;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"test".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 123; return { 1: a }[1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 123))] },
            ExpectedSnippet0Object { code_snippet: c"return Object.getPrototypeOf({ __proto__: null });".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(factory as *mut FactoryBase<Factory>))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 'test'; return { [a]: 1 }.test;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 'test'; return { b: a, [a]: a + 'ing' }['test']".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"testing".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"var a = 'proto_str';\nvar b = { [a]: 1, __proto__: { var : a } };\nreturn Object.getPrototypeOf(b).var".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"proto_str".as_ptr()))] },
            ExpectedSnippet0Object { code_snippet: c"var n = 'name';\nreturn { [n]: 'val', get a() { return 987 } }['a'];".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 987))] },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 4096>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 4096>, 4096>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 4096>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_OBJECT_LITERALS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_object_literals_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_OBJECT_LITERALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderObjectLiterals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1857,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1857,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1857,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_object_literals_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_OBJECT_LITERALS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_OBJECT_LITERALS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderObjectLiteralsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 14] = [ExpectedSnippet1 { code_snippet: c"if (p1 > 1) return 1;\nreturn -1;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet1 { code_snippet: c"if (p1 > 1) return 1;\nreturn -1;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet1 { code_snippet: c"if (p1 > 1) { return 1; } else { return -1; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet1 { code_snippet: c"if (p1 > 1) { return 1; } else { return -1; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet1 { code_snippet: c"if (p1 > 50) {\n  return 1;\n} else if (p1 < 10) {\n   return 10;\n} else {\n   return -10;\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 51))] }, ExpectedSnippet1 { code_snippet: c"if (p1 > 50) {\n  return 1;\n} else if (p1 < 10) {\n   return 10;\n} else {\n   return 100;\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 9))] }, ExpectedSnippet1 { code_snippet: c"if (p1 > 50) {\n  return 1;\n} else if (p1 < 10) {\n   return 10;\n} else {\n   return 100;\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10))] }, ExpectedSnippet1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10))] }, ExpectedSnippet1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -2)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -11))] }, ExpectedSnippet1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -10))] }, ExpectedSnippet1 { code_snippet: c"var b = 20, c;if (p1 >= 0) {\n   if (b > 0) { c = 2; } else { c = 3; }\n} else {\n   if (b < -10) { c = -2; } else { c = -1; }\n}return c;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1))] }, ExpectedSnippet1 { code_snippet: c"var b = 20, c = 10;if (p1 >= 0) {\n   if (b < 0) { c = 2; }\n} else {\n   if (b < -10) { c = -2; } else { c = -1; }\n}return c;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet1 { code_snippet: c"var x = 2, a = 10, b = 20, c, d;x = 0;if (a) {\n   b = x;   if (b > 0) { c = 2; } else { c = 3; }\n   x = 4; d = 2;} else {\n   d = 3;\n}x = d;function f1() {x}return x + c;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 5)), Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_IF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_if_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_IF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1914,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1914,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1914,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_if_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_IF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_IF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderIfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet1; 4] = [
            ExpectedSnippet1 {
                code_snippet: c"return (p1 > 1) ? 1 : -1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return (p1 > 1) ? 1 : -1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return (p1 > 50) ? 1 : ((p1 < 10) ? 10 : -10);".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: c"return (p1 > 50) ? 1 : ((p1 < 10) ? 10 : -10);".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -10),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 20),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONDITIONAL_OPERATOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_conditional_operator_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONDITIONAL_OPERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderConditionalOperator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2021,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2021,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2021,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_conditional_operator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONDITIONAL_OPERATOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONDITIONAL_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConditionalOperatorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let switch_code: *const i8 = c"switch (p1) {\n  case 1: return 0;\n  case 2: return 1;\n  case 3:\n  case 4: return 2;\n  case 9: break;\n  default: return 3;\n}\nreturn 9;".as_ptr();
        let mut snippets: [ExpectedSnippet1; 7] = [
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 9),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 9),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 5),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 6),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_switch_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2049,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2049,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2049,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest>,
                >(TestFactoryImplVtable::<
                    RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest,
                >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_switch_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let switch_code: *const i8 = c"var x = 10;switch (p1) {\n  case 1: x = 0;\n  case 2: x = 1;\n  case 3:\n  case 4: x = 2; break;\n  case 5: x = 3;\n  case 9: break;\n  default: x = 4;\n}\nreturn x;".as_ptr();
        let mut snippets: [ExpectedSnippet1; 7] = [
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 5),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 9),
                    ),
                ],
            },
            ExpectedSnippet1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 4),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 6),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet1).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject::call(
                        &raw mut callable,
                        ExpectedSnippet1::parameter((&raw mut snippets as *mut ExpectedSnippet1).add(i), 0),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet1::return_value_2((&raw mut snippets as *mut ExpectedSnippet1).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_switch_merge_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderSwitchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2094,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2094,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2094,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_switch_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_MERGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_SWITCH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderSwitchMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let switch_code: *const i8 = c"switch (p1) {\n  case 0: {    switch (p2) { case 0: return 0; case 1: return 1; case 2: break; }\n    return -1;  }\n  case 1: {    switch (p2) { case 0: return 2; case 1: return 3; }\n  }\n  case 2: break;  }\nreturn -2;".as_ptr();
        let mut snippets: [ExpectedSnippet2; 8] = [
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, -2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 2048>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 2048>, 2048>(script),
                    c"function %s(p1, p2) { %s };\n%s(0, 0);".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet2).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 2048>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallableObject_2);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallableObject_2>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallableObject_2::call(
                        &raw mut callable,
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 0),
                        ExpectedSnippet2::parameter((&raw mut snippets as *mut ExpectedSnippet2).add(i), 1),
                    )
                    .to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        ExpectedSnippet2::return_value_2((&raw mut snippets as *mut ExpectedSnippet2).add(i))
                            .deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NESTED_SWITCH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_nested_switch_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NESTED_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderNestedSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2141,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2141,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2141,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_nested_switch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NESTED_SWITCH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_NESTED_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderNestedSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 2] = [ExpectedSnippet0Object { code_snippet: c"var x = 0;\nmy_heart: {\n  x = x + 1;\n  break my_heart;\n  x = x + 2;\n}\nreturn x;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\noutta_here: {\n  for (var x = 0; x < 10; ++x) {\n    for (var y = 0; y < 3; ++y) {\n      ++sum;\n      if (x + y == 12) { break outta_here; }\n    }\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 3e01))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_BREAKABLE_BLOCKS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_breakable_blocks_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_BREAKABLE_BLOCKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderBreakableBlocks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2199,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2199,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2199,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_breakable_blocks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_BREAKABLE_BLOCKS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_BREAKABLE_BLOCKS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderBreakableBlocksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 6] = [ExpectedSnippet0Object { code_snippet: c"var x = 1; while (x < 1) { x *= 100; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1, y = 0; while (x < 7) { y += x * x; x += 1; } return y;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 91))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1; while (true) { x += 1; if (x == 10) break; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 10))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1; while (false) { x += 1; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet0Object { code_snippet: c"var x = 0;\nwhile (true) {\n  while (x < 10) {\n    x = x * x + 1;\n  }  x += 1;\n  break;\n}\nreturn x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 27))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1, y = 0;\nwhile (x < 7) {\n  x += 1;\n  if (x == 2) continue;\n  if (x == 3) continue;\n  y += x * x;\n  if (x == 4) break;\n}\nreturn y;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 16))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WHILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_while_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WHILE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderWhile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2237,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2237,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2237,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_while_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WHILE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WHILE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderWhileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 5] = [ExpectedSnippet0Object { code_snippet: c"var x = 1; do { x *= 100; } while (x < 100); return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1; do { x = x * x + 1; } while (x < 7) return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 26))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1; do { x += 1; } while (false); return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet0Object { code_snippet: c"var x = 1, y = 0;\ndo {\n  x += 1;\n  if (x == 2) continue;\n  if (x == 3) continue;\n  y += x * x;\n  if (x == 4) break;\n} while (x < 7);\nreturn y;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 16))] }, ExpectedSnippet0Object { code_snippet: c"var x = 0, sum = 0;\ndo {\n  do {\n    ++sum;\n    ++x;\n  } while (sum < 1 || x < 2)\n  do {\n    ++x;\n  } while (x < 1)\n} while (sum < 3)\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(factory as *mut FactoryBase<Factory>, 3.0))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_do_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderDo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2283,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2283,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2283,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_do_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 11] = [ExpectedSnippet0Object { code_snippet: c"for (var x = 0;; x = 2 * x + 1) { if (x > 10) return x; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 15))] }, ExpectedSnippet0Object { code_snippet: c"for (var x = 0; true; x = 2 * x + 1) { if (x > 100) return x; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 127))] }, ExpectedSnippet0Object { code_snippet: c"for (var x = 0; false; x = 2 * x + 1) { if (x > 100) return x; } return 0;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet0Object { code_snippet: c"for (var x = 0; x < 200; x = 2 * x + 1) { x = x; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 255))] }, ExpectedSnippet0Object { code_snippet: c"for (var x = 0; x < 200; x = 2 * x + 1) {} return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 255))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var x = 0; x < 200; x += 1) {\n  if (x % 2) continue;\n  if (sum > 10) break;\n  sum += x;\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 12))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var w = 0; w < 2; w++) {\n  for (var x = 0; x < 200; x += 1) {\n    if (x % 2) continue;\n    if (x > 4) break;\n    sum += x + w;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 15))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var w = 0; w < 2; w++) {\n  if (w == 1) break;\n  for (var x = 0; x < 200; x += 1) {\n    if (x % 2) continue;\n    if (x > 4) break;\n    sum += x + w;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 6))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var w = 0; w < 3; w++) {\n  if (w == 1) continue;\n  for (var x = 0; x < 200; x += 1) {\n    if (x % 2) continue;\n    if (x > 4) break;\n    sum += x + w;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 18))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var x = 1; x < 10; x += 2) {\n  for (var y = x; y < x + 2; y++) {\n    sum += y * y;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 385))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var x = 0; x < 5; x++) {\n  for (var y = 0; y < 5; y++) {\n    ++sum;\n  }\n}\nfor (var x = 0; x < 5; x++) {\n  for (var y = 0; y < 5; y++) {\n    ++sum;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 50))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_for_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2329,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2329,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2329,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_for_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 8] = [ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nvar empty = null;\nfor (var x in empty) { sum++; }\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 100;\nvar empty = 1;\nfor (var x in empty) { sum++; }\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet0Object { code_snippet: c"for (var x in [ 10, 20, 30 ]) {}\nreturn 2;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet0Object { code_snippet: c"var last = 0;\nfor (var x in [ 10, 20, 30 ]) {\n  last = x;\n}\nreturn +last;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet0Object { code_snippet: c"var first = -1;\nfor (var x in [ 10, 20, 30 ]) {\n  first = +x;\n  if (first > 0) break;\n}\nreturn first;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet0Object { code_snippet: c"var first = -1;\nfor (var x in [ 10, 20, 30 ]) {\n  if (first >= 0) continue;\n  first = x;\n}\nreturn +first;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var x in [ 10, 20, 30 ]) {\n  for (var y in [ 11, 22, 33, 44, 55, 66, 77 ]) {\n    sum += 1;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 21))] }, ExpectedSnippet0Object { code_snippet: c"var sum = 0;\nfor (var x in [ 10, 20, 30 ]) {\n  for (var y in [ 11, 22, 33, 44, 55, 66, 77 ]) {\n    if (sum == 7) break;\n    if (sum == 6) continue;\n    sum += 1;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_from_int(factory as *mut FactoryBase<Factory>, 6))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_IN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_for_in_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_IN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderForIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2420,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2420,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2420,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_for_in_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_IN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_IN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForInTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 12] = [ExpectedSnippet0Object { code_snippet: c"  var r = 0;\n  for (var a of [0,6,7,9]) { r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(22), isolate))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  for (var a of 'foobar') { r = a + r; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"raboof".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var a = [1, 2, 3];\n  a.name = 4;\n  var r = 0;\n  for (var x of a) { r += x; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(6), isolate))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[0]; r += a; } return r;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"123".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[2]; r += a; } return r;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"12undefined".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data; r += a; } return r;".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"123".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') break;\n    r += a;\n  }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"foo".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') continue;\n    r += a;\n  }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"fooar".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[2] = 567; r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"125674".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[4] = 567; r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1234567".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[5] = 567; r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1234undefined567".as_ptr()))] }, ExpectedSnippet0Object { code_snippet: c"  var r = '';\n  var obj = new Object();\n  obj[Symbol.iterator] = function() { return {\n    index: 3,\n    data: ['a', 'b', 'c', 'd'],    next: function() {      return {        done: this.index == -1,\n        value: this.index < 0 ? undefined : this.data[this.index--]\n      }\n    }\n    }}\n  for (a of obj) { r += a }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::from_handle::<string::String>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"dcba".as_ptr()))] }];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_for_of_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderForOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2489,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2489,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2489,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_for_of_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_OF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest),
    pub setup:
        unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_FOR_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderForOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_jump_with_constants_and_wide_constants(
            this as *mut RunBytecodeGraphBuilderTest,
            0,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_0_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_0_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"JumpWithConstantsAndWideConstants_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2578,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test>::new_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_jump_with_constants_and_wide_constants(
            this as *mut RunBytecodeGraphBuilderTest,
            1,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_1_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_1_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"JumpWithConstantsAndWideConstants_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2578,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test>::new_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_jump_with_constants_and_wide_constants(
            this as *mut RunBytecodeGraphBuilderTest,
            2,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_2_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"JumpWithConstantsAndWideConstants_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2578,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test>::new_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test {
    pub unsafe fn test_body(this: *mut Self) {
        RunBytecodeGraphBuilderTest::test_jump_with_constants_and_wide_constants(
            this as *mut RunBytecodeGraphBuilderTest,
            3,
        );
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_3_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_3_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"JumpWithConstantsAndWideConstants_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2578,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            UniquePtrRunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test>::new_run_bytecode_graph_builder_test_jump_with_constants_and_wide_constants_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

impl RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0TestVtable {
        destroy: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1TestVtable {
        destroy: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2TestVtable {
        destroy: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3TestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_JUMP_WITH_CONSTANTS_AND_WIDE_CONSTANTS3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3TestVtable {
        destroy: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestJumpWithConstantsAndWideConstants3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut snippets: [ExpectedSnippet0Object; 4] = [
            ExpectedSnippet0Object {
                code_snippet: c"with({x:42}) return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(42),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"with({}) { var y = 10; return y;}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var y = {x:42}; function inner() {   var x = 20;   with(y) return x;}return inner();"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(42),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var y = {x:42}; function inner(o) {   var x = 20;   with(o) return x;}return inner(y);"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(42),
                    isolate,
                ))],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WITH_STATEMENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_with_statement_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WITH_STATEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderWithStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2580,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2580,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2580,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_with_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WITH_STATEMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_WITH_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderWithStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // const declarations are block scoped.
        let mut snippets: [ExpectedSnippet0Object; 12] = [
            ExpectedSnippet0Object {
                code_snippet: c"const x = 3; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(3),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x = 10; x = x + 20; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(30),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x = 10; x = 20; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(20),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x; x = 20; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(20),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; { let x = 30; } return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x = 10; { let x = 20; } return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; eval('let x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; eval('const x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; { const x = 20; } return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var x = 10; { const x = 20; return x;} return -1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(20),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet:
                    c"var a = 10;\nfor (var i = 0; i < 10; ++i) {\n const x = i;\n a = a + x;\n}\nreturn a;\n".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(55),
                    isolate,
                ))],
            },
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() {'use strict'; %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_const_declaration_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderConstDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2615,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2615,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2615,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_const_declaration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet0Object; 4] = [
            ExpectedSnippet0Object {
                code_snippet: c"const x = 3; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(3),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x = 10; x = x + 20; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(30),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x; x = 20; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(20),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"let x; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                    FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(snippets) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() {'use strict'; %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut snippets as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_const_declaration_lookup_slots_test_test_info()
 {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderConstDeclarationLookupSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2673,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2673,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2673,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest,
                    >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_const_declaration_lookup_slots_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_DECLARATION_LOOKUP_SLOTS_TEST_VTABLE:
    rt::Const<(rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTestVtable {
            destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest::destroy,
            delete: |p0| unsafe {
                RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstDeclarationLookupSlotsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let prologue: *const i8 = c"function OuterMost() {\n  const outerConst = 10;\n  let outerLet = 20;\n  function Outer() {\n    function Inner() {\n      this.innerFunc = function() { ".as_ptr();
        let epilogue: *const i8 = c"      }\n    }\n    this.getInnerFunc =         function() {return new Inner().innerFunc;}\n  }\n  this.getOuterFunc =     function() {return new Outer().getInnerFunc();}}\nvar f = new OuterMost().getOuterFunc();\nf();\n".as_ptr();
        // Tests for let / constant.
        let mut const_decl: [ExpectedSnippet0Object; 6] = [
            ExpectedSnippet0Object {
                code_snippet: c"return outerConst;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(10),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"return outerLet;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(20),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"outerLet = 30; return outerLet;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(30),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var outerLet = 40; return outerLet;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(40),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"var outerConst = 50; return outerConst;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(50),
                    isolate,
                ))],
            },
            ExpectedSnippet0Object {
                code_snippet: c"try { outerConst = 30 } catch(e) { return -1; }".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                    Smi::from_int(-1),
                    isolate,
                ))],
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(const_decl) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        prologue,
                        (*(&raw mut const_decl as *mut ExpectedSnippet0Object).add(i)).code_snippet,
                        epilogue
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
                    &raw mut callable,
                    &raw mut tester,
                    FUNCTION_NAME.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::from_handle(
                    BytecodeGraphCallable::call(&raw mut callable).to_handle_checked(),
                );
                check!(
                    Object::same_value(
                        return_value.deref_object(),
                        (*(&raw mut const_decl as *mut ExpectedSnippet0Object).add(i)).return_value().deref_object()
                    ),
                    c"Object::SameValue(*return_value, *const_decl[i].return_value())"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_const_in_lookup_context_chain_test_test_info()
 {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderConstInLookupContextChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2714,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2714,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2714,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_const_in_lookup_context_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_CONST_IN_LOOKUP_CONTEXT_CHAIN_TEST_VTABLE: rt::Const<
    (rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderConstInLookupContextChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut illegal_const_decl: [ExpectedSnippet0Str; 6] = [
            ExpectedSnippet0Str {
                code_snippet: c"const x = x = 10 + 3; return x;".as_ptr(),
                return_value_and_parameters: [
                    c"Uncaught ReferenceError: Cannot access 'x' before initialization".as_ptr()
                ],
            },
            ExpectedSnippet0Str {
                code_snippet: c"const x = 10; x = 20; return x;".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"const x = 10; { x = 20; } return x;".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"const x = 10; eval('x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
            ExpectedSnippet0Str {
                code_snippet: c"let x = x + 10; return x;".as_ptr(),
                return_value_and_parameters: [
                    c"Uncaught ReferenceError: Cannot access 'x' before initialization".as_ptr()
                ],
            },
            ExpectedSnippet0Str {
                code_snippet: c"'use strict'; (function f1() { f1 = 123; })() ".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < arraysize!(illegal_const_decl) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut illegal_const_decl as *mut ExpectedSnippet0Str).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let message = Message::get(Local::<Message>::arrow(&BytecodeGraphTester::check_throws_return_message(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    (*(&raw mut illegal_const_decl as *mut ExpectedSnippet0Str).add(i)).return_value(),
                );
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<String>::arrow(&raw const message) as *const Value,
                        v8_isolate::Isolate::get_current_context(
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                            )
                        ),
                        Local::<Value>::from_local(expected_string)
                    )),
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i += 1;
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < arraysize!(illegal_const_decl) {
            {
                rt::local!(script, array<i8, 1024>);
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 1024>, 1024>(script),
                    c"function %s() {'use strict'; %s }\n%s();".as_ptr(),
                    rt::va!(
                        FUNCTION_NAME.p() as *const i8,
                        (*(&raw mut illegal_const_decl as *mut ExpectedSnippet0Str).add(i)).code_snippet,
                        FUNCTION_NAME.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(isolate, array::<i8, 1024>::data(script));
                let message = Message::get(Local::<Message>::arrow(&BytecodeGraphTester::check_throws_return_message(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    (*(&raw mut illegal_const_decl as *mut ExpectedSnippet0Str).add(i)).return_value(),
                );
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<String>::arrow(&raw const message) as *const Value,
                        v8_isolate::Isolate::get_current_context(
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                            )
                        ),
                        Local::<Value>::from_local(expected_string)
                    )),
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i += 1;
        }
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ILLEGAL_CONST_DECLARATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_illegal_const_declaration_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ILLEGAL_CONST_DECLARATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderIllegalConstDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2761,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2761,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2761,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest,
                        >::new_run_bytecode_graph_builder_test_bytecode_graph_builder_illegal_const_declaration_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ILLEGAL_CONST_DECLARATION_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_ILLEGAL_CONST_DECLARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderIllegalConstDeclarationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountBreakDebugDelegate {
    pub base: DebugDelegate,
    pub debug_break_count: i32,
}

impl CountBreakDebugDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DebugDelegate::new(), debug_break_count: 0 };
        this.base.vptr = &raw const COUNT_BREAK_DEBUG_DELEGATE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DebugDelegate::destroy(this as *mut DebugDelegate); }

    #[inline]
    pub unsafe fn break_program_requested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const VectorI32Allocator,
        break_reasons: EnumSet<BreakReason>,
    ) {
        (*this).debug_break_count = (*this).debug_break_count.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountBreakDebugDelegateVtable {
    pub destroy: unsafe fn(*mut CountBreakDebugDelegate),
    pub delete: unsafe fn(*mut CountBreakDebugDelegate),
    pub script_compiled: unsafe fn(*mut CountBreakDebugDelegate, usize, bool),
    pub break_program_requested: unsafe fn(*mut CountBreakDebugDelegate, usize, *const VectorI32Allocator, u32),
    pub break_on_instrumentation: unsafe fn(*mut CountBreakDebugDelegate, usize, i32) -> i32,
    pub exception_thrown: unsafe fn(*mut CountBreakDebugDelegate, usize, usize, usize, bool, u32),
    pub is_function_blackboxed:
        unsafe fn(*mut CountBreakDebugDelegate, usize, *const Location, *const Location) -> bool,
    pub should_be_skipped: unsafe fn(*mut CountBreakDebugDelegate, usize, i32, i32) -> bool,
    pub should_enter_function: unsafe fn(*mut CountBreakDebugDelegate, usize, *const Location, *const Location) -> bool,
    pub breakpoint_condition_evaluated: unsafe fn(*mut CountBreakDebugDelegate, usize, i32, bool, usize),
}

pub static COUNT_BREAK_DEBUG_DELEGATE_VTABLE: rt::Const<(rt::VTable<CountBreakDebugDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CountBreakDebugDelegateVtable {
            destroy: CountBreakDebugDelegate::destroy,
            delete: |p0| unsafe {
                CountBreakDebugDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            script_compiled: |p0, p1, p2| unsafe {
                DebugDelegate::script_compiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            break_program_requested: |p0, p1, p2, p3| unsafe {
                CountBreakDebugDelegate::break_program_requested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest {
    pub base: RunBytecodeGraphBuilderTest,
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut delegate = CountBreakDebugDelegate::new();
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        set_debug_delegate(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw mut delegate as *mut DebugDelegate,
        );
        let snippet = ExpectedSnippet0Object {
            code_snippet: c"function f() {  debugger;}f();".as_ptr(),
            return_value_and_parameters: [Handle::<Object>::from_handle::<Undefined>(
                FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            )],
        };
        let mut tester = BytecodeGraphTester::new(isolate, snippet.code_snippet);
        let mut callable = rt::room!(BytecodeGraphCallable);
        BytecodeGraphTester::get_callable::<BytecodeGraphCallable>(
            &raw mut callable,
            &raw mut tester,
            FUNCTION_NAME.p() as *const i8,
        );
        let return_value =
            DirectHandle::<Object>::from_handle(BytecodeGraphCallable::call(&raw mut callable).to_handle_checked());
        set_debug_delegate(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            std::ptr::null_mut::<DebugDelegate>(),
        );
        check!(
            return_value.is_identical_to::<Object>(snippet.return_value()),
            c"return_value.is_identical_to(snippet.return_value())"
        );
        check_eq!(2, delegate.debug_break_count, c"2 == delegate.debug_break_count");
    }
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DEBUGGER_STATEMENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_bytecode_graph_builder_test_bytecode_graph_builder_debugger_statement_test_test_info() {
    *RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DEBUGGER_STATEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunBytecodeGraphBuilderTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BytecodeGraphBuilderDebuggerStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2819,
                );
                t_2.live()
            },
            get_type_id_run_bytecode_graph_builder_test(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2819,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2819,
            ),
            UniquePtrRunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest>>(TestFactoryImplVtable::<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest>::new_run_bytecode_graph_builder_test_bytecode_graph_builder_debugger_statement_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunBytecodeGraphBuilderTest::construct(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DEBUGGER_STATEMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RunBytecodeGraphBuilderTest::destroy(this as *mut RunBytecodeGraphBuilderTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTestVtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest),
    pub set_up: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest),
    pub tear_down: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest),
    pub test_body: unsafe fn(*mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest),
    pub setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_BYTECODE_GRAPH_BUILDER_TEST_BYTECODE_GRAPH_BUILDER_DEBUGGER_STATEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTestVtable {
        destroy: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest::destroy,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunBytecodeGraphBuilderTestBytecodeGraphBuilderDebuggerStatementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
