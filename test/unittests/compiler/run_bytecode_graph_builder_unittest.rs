// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-bytecode-graph-builder-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5e37_55e37, __Cr_unique_ptr_6d95_66d95, __Cr_unique_ptr_7772_d7772, __Cr_unique_ptr_ed1d_2ed1d,
    __Cr_unique_ptr_ee6b_6ee6b, __Cr_unique_ptr_f4b7_df4b7, make_unique_T_712, unique_ptr_01b7, unique_ptr_0613,
    unique_ptr_0680, unique_ptr_06f7, unique_ptr_08ad, unique_ptr_125b, unique_ptr_1af2, unique_ptr_1dde,
    unique_ptr_1f7f, unique_ptr_20a0, unique_ptr_21e7, unique_ptr_220d, unique_ptr_244c, unique_ptr_2f65,
    unique_ptr_3249, unique_ptr_32fb, unique_ptr_347d, unique_ptr_395e, unique_ptr_39cc, unique_ptr_3ecb,
    unique_ptr_4177, unique_ptr_470c, unique_ptr_519e, unique_ptr_68bd, unique_ptr_6a8c, unique_ptr_758f,
    unique_ptr_75e0, unique_ptr_7720, unique_ptr_7b45, unique_ptr_7e25, unique_ptr_7e57, unique_ptr_8245,
    unique_ptr_82dc, unique_ptr_83de, unique_ptr_8ba2, unique_ptr_917d, unique_ptr_9ce3, unique_ptr_a326,
    unique_ptr_a3e8, unique_ptr_a513, unique_ptr_aa7a, unique_ptr_ad4a, unique_ptr_ad50, unique_ptr_b594,
    unique_ptr_b846, unique_ptr_b84f, unique_ptr_bc93, unique_ptr_c7d2, unique_ptr_ca02, unique_ptr_cb31,
    unique_ptr_dd30, unique_ptr_df14, unique_ptr_e012, unique_ptr_eac9, unique_ptr_ebbd, unique_ptr_f1d6,
    unique_ptr_f48f, unique_ptr_f827, unique_ptr_fa02, unique_ptr_fd89, unique_ptr_fde4, unique_ptr_ff0e,
};
use crate::lib::__vector::vector::vector_i32;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strings::SNPrintF;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::allocation_type;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::debug::debug_interface::{
    DebugDelegate, DebugDelegate_ActionAfterInstrumentation, ExceptionType, SetDebugDelegate,
};
use crate::src::debug::interface_types::Location;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, handle_Smi};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RunBytecodeGraphBuilderTest;
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static kFunctionName: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"f"));

pub static kCompareOperators: rt::Const<[Token_Value; 8]> = rt::Const::new([
    Token::kEq,
    Token::kNotEq,
    Token::kEqStrict,
    Token::kNotEqStrict,
    Token::kLessThan,
    Token::kLessThanEq,
    Token::kGreaterThan,
    Token::kGreaterThanEq,
]);

pub const SMI_MAX: i32 = (1 << 30) - 1;

pub const SMI_MIN: i32 = -(1 << 30);

pub unsafe fn CallFunction(isolate: *mut Isolate, function: DirectHandle<JSFunction>) -> MaybeHandle<Object> {
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        base_Vector_d161b::<DirectHandle<Object>>::new(),
    )
}

pub unsafe fn CallFunction_Handle_Object_1d7e(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Object>,
    args_4: Handle<Object>,
    args_5: Handle<Object>,
) -> MaybeHandle<Object> {
    let mut arguments: [DirectHandle<Object>; 3] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_4),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 3),
    )
}

pub unsafe fn CallFunction_Handle_Object_Handle_Object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Object>,
    args_4: Handle<Object>,
) -> MaybeHandle<Object> {
    let mut arguments: [DirectHandle<Object>; 2] = [
        DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args_4),
    ];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 2),
    )
}

pub unsafe fn CallFunction_Handle_Object(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<Object>,
) -> MaybeHandle<Object> {
    let mut arguments: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_f08ef(args)];
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(&raw mut arguments as *const DirectHandle<Object>, 1),
    )
}

pub unsafe fn CompileRun(isolate: *mut crate::include::v8_isolate::Isolate, source: *const i8) -> Local<Value> {
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    let mut result = Local::<Value>::new();
    if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Script::Run(Local::<Script>::op_arrow(&raw const script), context),
        &raw mut result,
    ) {
        result
    } else {
        Local::<Value>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_vtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallable),
    pub delete: unsafe fn(*mut BytecodeGraphCallable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static BytecodeGraphCallable_VTABLE: rt::Const<(rt::VTable<BytecodeGraphCallable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGraphCallable_vtable {
            destroy: BytecodeGraphCallable::dtor,
            delete: |p0| unsafe {
                BytecodeGraphCallable::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_Handle_Object_1ed3_vtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallable_Handle_Object_1ed3),
    pub delete: unsafe fn(*mut BytecodeGraphCallable_Handle_Object_1ed3),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_Handle_Object_1ed3 {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static BytecodeGraphCallable_Handle_Object_1ed3_VTABLE: rt::Const<(
    rt::VTable<BytecodeGraphCallable_Handle_Object_1ed3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGraphCallable_Handle_Object_1ed3_vtable {
        destroy: BytecodeGraphCallable_Handle_Object_1ed3::dtor,
        delete: |p0| unsafe {
            BytecodeGraphCallable_Handle_Object_1ed3::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_Handle_Object_Handle_Object_vtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallable_Handle_Object_Handle_Object),
    pub delete: unsafe fn(*mut BytecodeGraphCallable_Handle_Object_Handle_Object),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_Handle_Object_Handle_Object {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static BytecodeGraphCallable_Handle_Object_Handle_Object_VTABLE: rt::Const<(
    rt::VTable<BytecodeGraphCallable_Handle_Object_Handle_Object_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGraphCallable_Handle_Object_Handle_Object_vtable {
        destroy: BytecodeGraphCallable_Handle_Object_Handle_Object::dtor,
        delete: |p0| unsafe {
            BytecodeGraphCallable_Handle_Object_Handle_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_Handle_Object_vtable {
    pub destroy: unsafe fn(*mut BytecodeGraphCallable_Handle_Object),
    pub delete: unsafe fn(*mut BytecodeGraphCallable_Handle_Object),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphCallable_Handle_Object {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub function_: Handle<JSFunction>,
}

pub static BytecodeGraphCallable_Handle_Object_VTABLE: rt::Const<(
    rt::VTable<BytecodeGraphCallable_Handle_Object_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGraphCallable_Handle_Object_vtable {
        destroy: BytecodeGraphCallable_Handle_Object::dtor,
        delete: |p0| unsafe {
            BytecodeGraphCallable_Handle_Object::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BytecodeGraphCallable {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const BytecodeGraphCallable_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(this: *mut Self) -> MaybeHandle<Object> {
        CallFunction((*this).isolate_, DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).function_))
    }
}

impl BytecodeGraphCallable_Handle_Object_1ed3 {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const BytecodeGraphCallable_Handle_Object_1ed3_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        CallFunction_Handle_Object_1d7e(
            (*this).isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).function_),
            args,
            args_2,
            args_3,
        )
    }
}

impl BytecodeGraphCallable_Handle_Object_Handle_Object {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const BytecodeGraphCallable_Handle_Object_Handle_Object_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>, args_2: Handle<Object>) -> MaybeHandle<Object> {
        CallFunction_Handle_Object_Handle_Object(
            (*this).isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).function_),
            args,
            args_2,
        )
    }
}

impl BytecodeGraphCallable_Handle_Object {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, function: Handle<JSFunction>) -> Self {
        Self {
            vptr: &raw const BytecodeGraphCallable_Handle_Object_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            function_: function,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn call(this: *mut Self, args: Handle<Object>) -> MaybeHandle<Object> {
        CallFunction_Handle_Object(
            (*this).isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).function_),
            args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphTester_vtable {
    pub destroy: unsafe fn(*mut BytecodeGraphTester),
    pub delete: unsafe fn(*mut BytecodeGraphTester),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphTester {
    pub vptr: *const rt::Table,
    pub isolate_: *mut Isolate,
    pub script_: *const i8,
}

pub static BytecodeGraphTester_VTABLE: rt::Const<(rt::VTable<BytecodeGraphTester_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGraphTester_vtable {
            destroy: BytecodeGraphTester::dtor,
            delete: |p0| unsafe {
                BytecodeGraphTester::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BytecodeGraphTester {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, script: *const i8, filter: *const i8) -> Self {
        let this = Self {
            vptr: &raw const BytecodeGraphTester_VTABLE.0.0.slots as *const rt::Table,
            isolate_: isolate,
            script_: script,
        };
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn GetCallable(ret: *mut BytecodeGraphCallable, this: *mut Self, functionName: *const i8) {
        *ret = BytecodeGraphCallable::new((*this).isolate_, Self::GetFunction(this, functionName));
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object_a796(
        ret: *mut BytecodeGraphCallable_Handle_Object_1ed3,
        this: *mut Self,
        functionName: *const i8,
    ) {
        *ret = BytecodeGraphCallable_Handle_Object_1ed3::new((*this).isolate_, Self::GetFunction(this, functionName));
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object_Handle_Object(
        ret: *mut BytecodeGraphCallable_Handle_Object_Handle_Object,
        this: *mut Self,
        functionName: *const i8,
    ) {
        *ret = BytecodeGraphCallable_Handle_Object_Handle_Object::new(
            (*this).isolate_,
            Self::GetFunction(this, functionName),
        );
    }

    #[inline]
    pub unsafe fn GetCallable_Handle_Object(
        ret: *mut BytecodeGraphCallable_Handle_Object,
        this: *mut Self,
        functionName: *const i8,
    ) {
        *ret = BytecodeGraphCallable_Handle_Object::new((*this).isolate_, Self::GetFunction(this, functionName));
    }

    #[inline]
    pub unsafe fn CheckThrowsReturnMessage(this: *mut Self) -> Local<Message> {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate_ as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let mut callable = rt::room!(BytecodeGraphCallable);
        Self::GetCallable(&raw mut callable, this, kFunctionName.p() as *const i8);
        let no_result =
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(BytecodeGraphCallable::call(&raw mut callable));
        rt::check!(Isolate::has_exception((*this).isolate_), V8_Fatal, c"isolate_->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
        rt::check!(!TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"!try_catch.Message().IsEmpty()");
        TryCatch::Message(try_catch)
    }

    #[inline]
    pub unsafe fn GetFunction(this: *mut Self, functionName: *const i8) -> Handle<JSFunction> {
        let v8_isolate = (*this).isolate_ as *mut crate::include::v8_isolate::Isolate;
        let context = crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate);
        CompileRun(v8_isolate, (*this).script_);
        let api_function =
            Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                        &raw const context,
                    ))),
                    context,
                    Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(
                        &mut String_::NewFromUtf8(v8_isolate, functionName, new_string_type::kNormal, -1),
                    )),
                ),
            ));
        let function = internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
            Utils::OpenHandle_Function_ptr(Local::<Function>::op_deref(&raw const api_function), false),
            SourceLocation::CurrentIfDebug(),
        );
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            (*this).isolate_,
        );
        JSFunction::EnsureFeedbackVector(
            (*this).isolate_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
            &raw mut is_compiled_scope,
        );
        rt::check!(
            SharedFunctionInfo::HasBytecodeArray(
                JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"function->shared()->HasBytecodeArray()"
        );
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator((*this).isolate_), c"GetFunction".as_ptr());
        let _zone = rt::guard(zone);
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        rt::local!(compilation_info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            compilation_info,
            zone,
            (*this).isolate_,
            shared,
            function,
            code_kind::TURBOFAN_JS,
        );
        let _compilation_info = rt::guard(compilation_info);
        let code = DirectHandle::<Code>::internal_new_T_674_f08ef(
            Pipeline::GenerateCodeForTesting(compilation_info, (*this).isolate_).ToHandleChecked(),
        );
        JSFunction::UpdateOptimizedCode(
            function.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        function
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectedSnippet<const N: i32, T, const M: usize> {
    pub code_snippet: *const i8,
    pub return_value_and_parameters: [T; M],
}

pub type ExpectedSnippet_0_const_i8_ptr = ExpectedSnippet<0, *const i8, 1>;

pub type ExpectedSnippet_0 = ExpectedSnippet<0, Handle<Object>, 1>;

pub type ExpectedSnippet_1 = ExpectedSnippet<1, Handle<Object>, 2>;

pub type ExpectedSnippet_2 = ExpectedSnippet<2, Handle<Object>, 3>;

pub type ExpectedSnippet_3 = ExpectedSnippet<3, Handle<Object>, 4>;

impl<T: Copy> ExpectedSnippet<0, T, 1> {
    #[inline]
    pub unsafe fn compiler_return_value_const_1e261(self) -> T { self.return_value_and_parameters[0] }
}

impl<const N: i32, const M: usize> ExpectedSnippet<N, Handle<Object>, M> {
    #[inline]
    pub unsafe fn compiler_return_value_const_46d35(this: *const Self) -> Handle<Object> {
        (*this).return_value_and_parameters[0]
    }

    #[inline]
    pub unsafe fn parameter(this: *const Self, i: i32) -> Handle<Object> {
        let _cmp = CmpGEImpl_i32_i32(i, 0);
        rt::check!(_cmp, V8_Fatal, c"i >= 0");
        let _cmp = CmpLTImpl_i32_i32(i, N);
        rt::check!(_cmp, V8_Fatal, c"i < N");
        *(&raw const (*this).return_value_and_parameters as *const Handle<Object>).offset(1i32.wrapping_add(i) as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest),
    pub Setup: unsafe fn(*mut RunBytecodeGraphBuilderTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_VTABLE: rt::Const<(rt::VTable<RunBytecodeGraphBuilderTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunBytecodeGraphBuilderTest_vtable {
            destroy: RunBytecodeGraphBuilderTest::dtor,
            delete: |p0| unsafe {
                RunBytecodeGraphBuilderTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RunBytecodeGraphBuilderTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const RunBytecodeGraphBuilderTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn TestBytecodeGraphBuilderNamedStore(this: *mut Self, shard: usize) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let mut snippets: [ExpectedSnippet_1; 8] = [ExpectedSnippet_1 { code_snippet: c"return p1.val = 20;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"p1.type = 'int'; return p1.type;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"int".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"p1.name = 'def'; return p1[\"name\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; p1.val = 20; return p1.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10 })".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; return p1.type = 'int';".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"int".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; p1.val = 20; return p1[\"val\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10, name : 'abc'})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"var b = 'abc';\n p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = b;  p1.name = 'def'; return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; var b = 'def';\n p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc';  p1.name = 'abc'; p1.name = b; return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({ name : 'abc'})".as_ptr())] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            'next: {
                if i % 2 != shard {
                    break 'next;
                }
                rt::local!(script, __Cr_array_b7f31<i8, 3072>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<3072>(script),
                    c"function %s(p1) { %s };\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    __Cr_array_b7f31::<i8, 3072>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestBytecodeGraphBuilderKeyedStore(this: *mut Self, shard: usize) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_2; 8] = [ExpectedSnippet_2 { code_snippet: c"p1[p2] = 20; return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10})".as_ptr()), Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"val".as_ptr()))] }, ExpectedSnippet_2 { code_snippet: c"return p1[100] = 'def';".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_2 { code_snippet: c"var b = 100; p1[b] = 'def'; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; p1[p2] = 20; return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10 })".as_ptr()), Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"val".as_ptr()))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; return p1[100] = 20;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 10})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; var b = p2; p1[b] = 'def'; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_2 { code_snippet: c"var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  p1[p2] = 'def'; return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  p1[p2] = 'def'; return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"def".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({ 100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            'next: {
                if i % 2 != shard {
                    break 'next;
                }
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1, p2) { %s };\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_2).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_2::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_2).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestBytecodeGraphBuilderGlobals(this: *mut Self, shard: usize) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 10] = [ExpectedSnippet_0 { code_snippet: c"var global = 321;\n function f() { return global; };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 321))] }, ExpectedSnippet_0 { code_snippet: c"var global = 321;\nfunction f() { global = 123; return global };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 123))] }, ExpectedSnippet_0 { code_snippet: c"var global = function() { return 'abc'};\nfunction f() { return global(); };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var global = 456;\nfunction f() { 'use strict'; return global; };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 456))] }, ExpectedSnippet_0 { code_snippet: c"var global = 987;\nfunction f() { 'use strict'; global = 789; return global };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 789))] }, ExpectedSnippet_0 { code_snippet: c"var global = function() { return 'xyz'};\nfunction f() { 'use strict'; return global(); };\n f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"xyz".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var global = 'abc'; var global_obj = {val:123};\nfunction f() {\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\nreturn global; };\n f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var global = 'abc'; var global_obj = {val:123};\nfunction f() { 'use strict';\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\n var b = global_obj.name;\nglobal = 'xyz'; return global };\n f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"xyz".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"function f() { return typeof(undeclared_var); }\n; f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"undefined".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var defined_var = 10; function f() { return typeof(defined_var); }\n; f();\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"number".as_ptr()))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            'next: {
                if i % 2 != shard {
                    break 'next;
                }
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestJumpWithConstantsAndWideConstants(this: *mut Self, shard: usize) {
        let kStep: i32 = 46;
        let start = 7usize.wrapping_add(17usize.wrapping_mul(shard)) as i32;
        let mut constants = start;
        while constants < 300 {
            {
                rt::local!(filler_os, stringstream);
                stringstream::ctor(filler_os);
                let _filler_os = rt::guard(filler_os);
                // Generate a string that consumes constant pool entries and
                // spread out branch distances in script below.
                for i in 0..constants {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                (filler_os as *mut u8).add(16) as *mut ostream,
                                c"var x_ = 'x_".as_ptr(),
                            ),
                            i,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                let mut filler = rt::room!(string);
                stringstream::str__const(&raw mut filler, filler_os);
                let _filler = rt::guard(&raw mut filler);
                rt::local!(script_os, stringstream);
                stringstream::ctor(script_os);
                let _script_os = rt::guard(script_os);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (script_os as *mut u8).add(16) as *mut ostream,
                            c"function ".as_ptr(),
                        ),
                        kFunctionName.p() as *const i8,
                    ),
                    c"(a) {\n".as_ptr(),
                );
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((script_os as *mut u8).add(16) as *mut ostream, c"  ".as_ptr()),
                    &raw const filler,
                );
                op_shl_char_traits_i8_i8_ptr(
                    (script_os as *mut u8).add(16) as *mut ostream,
                    c"  for (var i = a; i < 2; i++) {\n".as_ptr(),
                );
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((script_os as *mut u8).add(16) as *mut ostream, c"  ".as_ptr()),
                    &raw const filler,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (script_os as *mut u8).add(16) as *mut ostream,
                            c"    if (i == 0) { ".as_ptr(),
                        ),
                        &raw const filler,
                    ),
                    c"i = 10; continue; }\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (script_os as *mut u8).add(16) as *mut ostream,
                            c"    else if (i == a) { ".as_ptr(),
                        ),
                        &raw const filler,
                    ),
                    c"i = 12; break; }\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (script_os as *mut u8).add(16) as *mut ostream,
                            c"    else { ".as_ptr(),
                        ),
                        &raw const filler,
                    ),
                    c" }\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr((script_os as *mut u8).add(16) as *mut ostream, c"  }\n".as_ptr());
                op_shl_char_traits_i8_i8_ptr((script_os as *mut u8).add(16) as *mut ostream, c"  return i;\n".as_ptr());
                op_shl_char_traits_i8_i8_ptr((script_os as *mut u8).add(16) as *mut ostream, c"}\n".as_ptr());
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        (script_os as *mut u8).add(16) as *mut ostream,
                        kFunctionName.p() as *const i8,
                    ),
                    c"(0);\n".as_ptr(),
                );
                let mut script = rt::room!(string);
                stringstream::str__const(&raw mut script, script_os);
                let _script = rt::guard(&raw mut script);
                let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                );
                let factory = Isolate::factory(isolate);
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    string::__Cr_c_str_const_e0295(&raw const script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                for a in 0..3i32 {
                    let return_val = DirectHandle::<Object>::internal_new_T_674_f08ef(
                        BytecodeGraphCallable_Handle_Object::call(
                            &raw mut callable,
                            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, a),
                            ),
                        )
                        .ToHandleChecked(),
                    );
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(
                        Cast_Smi_Object_Tagged(
                            return_val.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .value(),
                        *(RunBytecodeGraphBuilderTest_TestJumpWithConstantsAndWideConstants_results.p() as *const i32)
                            .offset(a as isize),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Cast<Smi>(*return_val).value() == results[a]");
                }
            }
            constants = constants.wrapping_add(kStep);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_TestJumpWithConstantsAndWideConstants_results: rt::Const<[i32; 3]> =
    rt::Const::new([11, 12, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 15] = [
            ExpectedSnippet_0 {
                code_snippet: c"return;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return null;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Null>(
                    FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return true;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(
                    FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return false;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<False>(
                    FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 0;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return +1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return -1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return +127;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 127),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return -128;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -128),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 0.001;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.001),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 3.7e-60;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 3.7e-60),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return -3.7e60;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, -3.7e60),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return '';".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        rt::EMPTY.as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 'catfood';".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"catfood".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return NaN;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<HeapNumber>(
                    FactoryBase::<Factory>::internal_nan_value_cf2f3(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ee6b_6ee6b);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderReturnStatements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                374,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                374,
            ),
            __Cr_unique_ptr_ee6b_6ee6b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test,
                >::internal_new_a5419());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderReturnStatements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 5] = [
            ExpectedSnippet_0 {
                code_snippet: c"return 1 + 1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 20 - 30;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 4 * 100;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 400),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 100 / 5;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return 25 % 7;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eac9);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderPrimitiveExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                407,
            ),
            unique_ptr_eac9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test,
                >::internal_new_417da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPrimitiveExpressions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        // Integers
        // Doubles
        // Strings
        let mut snippets: [ExpectedSnippet_2; 11] = [
            ExpectedSnippet_2 {
                code_snippet: c"return p1 + p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -70),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -73),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 + p2 + 3;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1139044),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 300),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1138741),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 - p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1100),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1000),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -100),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 * p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -100000),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1000),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -100),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 / p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -10),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1000),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -100),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 % p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 5),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 373),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 16),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 + p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        9.999,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        3.333,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        6.666,
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 - p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        -3.333,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        3.333,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        6.666,
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 * p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        3.333 * 6.666,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        3.333,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        6.666,
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 / p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        2.25,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        9.0,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        4.0,
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p1 + p2;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"abcdef".as_ptr(),
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"abc".as_ptr(),
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"def".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1, p2) { %s }\n%s(0, 0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_2).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 0),
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 1),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_2::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_2).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0613);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTwoParameterTests".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                431,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                431,
            ),
            unique_ptr_0613::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test,
                >::internal_new_d762b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTwoParameterTests_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 6] = [ExpectedSnippet_1 { code_snippet: c"return p1.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"return p1[\"name\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; return p1.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10 })".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; return p1[\"val\"];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10, name : 'abc'})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"var b;\n b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({name : 'abc'})".as_ptr())] }, ExpectedSnippet_1 { code_snippet: c"'use strict'; var b;\n b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name;  b = p1.name; return p1.name;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({ name : 'abc'})".as_ptr())] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fde4);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderNamedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                486,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                486,
            ),
            unique_ptr_fde4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test,
                >::internal_new_752f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_2; 8] = [ExpectedSnippet_2 { code_snippet: c"return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10})".as_ptr()), Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"val".as_ptr()))] }, ExpectedSnippet_2 { code_snippet: c"return p1[100];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_2 { code_snippet: c"var b = 100; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; return p1[p2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({val : 10 })".as_ptr()), Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"val".as_ptr()))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; return p1[100];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 10})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; var b = p2; return p1[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_2 { code_snippet: c"var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_2 { code_snippet: c"'use strict'; var b;\n b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2];  b = p1[p2]; return p1[p2];\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abc".as_ptr())), TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"({ 100 : 'abc'})".as_ptr()), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1, p2) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_2).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 0),
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 1),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_2::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_2).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7772_d7772);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderKeyedLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                518,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                518,
            ),
            __Cr_unique_ptr_7772_d7772::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test,
                >::internal_new_71915());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedLoad_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestBytecodeGraphBuilderNamedStore(this as *mut RunBytecodeGraphBuilderTest, 0);
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_519e);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderNamedStore_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            unique_ptr_519e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test,
                >::internal_new_b03e2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestBytecodeGraphBuilderNamedStore(this as *mut RunBytecodeGraphBuilderTest, 1);
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a513);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderNamedStore_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                564,
            ),
            unique_ptr_a513::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test,
                >::internal_new_d08df());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNamedStore_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestBytecodeGraphBuilderKeyedStore(this as *mut RunBytecodeGraphBuilderTest, 0);
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca02);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderKeyedStore_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            unique_ptr_ca02::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test,
                >::internal_new_9535b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestBytecodeGraphBuilderKeyedStore(this as *mut RunBytecodeGraphBuilderTest, 1);
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_244c);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderKeyedStore_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                566,
            ),
            unique_ptr_244c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test,
                >::internal_new_31d50());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderKeyedStore_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 3] = [
            ExpectedSnippet_1 {
                code_snippet: c"return p1.func();".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 25),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({func() { return 25; }})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1.func('abc');".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"abc".as_ptr(),
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({func(a) { return a; }})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1.func(1, 2, 3, 4, 5, 6, 7, 8);".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 36),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({func(a, b, c, d, e, f, g, h) {\n  return a + b + c + d + e + f + g + h;}})".as_ptr(),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1) { %s };\n%s({func() {}});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1af2);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderPropertyCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                568,
            ),
            unique_ptr_1af2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test,
                >::internal_new_0609c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderPropertyCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 3] = [ExpectedSnippet_0 { code_snippet: c"function counter() { this.count = 20; }\nfunction f() {\n  var c = new counter();\n  return c.count;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20))] }, ExpectedSnippet_0 { code_snippet: c"function counter(arg0) { this.count = 17; this.x = arg0; }\nfunction f() {\n  var c = new counter(6);\n  return c.count + c.x;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 23))] }, ExpectedSnippet_0 { code_snippet: c"function counter(arg0, arg1) {\n  this.count = 17; this.x = arg0; this.y = arg1;\n}\nfunction f() {\n  var c = new counter(3, 5);\n  return c.count + c.x + c.y;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 25))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ed1d_2ed1d);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCallNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                596,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                596,
            ),
            __Cr_unique_ptr_ed1d_2ed1d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test,
                >::internal_new_2dad1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 3] = [ExpectedSnippet_0 { code_snippet: c"function f() {\n  function counter() { this.count = 20; }\n  var c = new counter();\n  return c.count;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20))] }, ExpectedSnippet_0 { code_snippet: c"function f() {\n  function counter(arg0) { this.count = 17; this.x = arg0; }\n  var c = new counter(6);\n  return c.count + c.x;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 23))] }, ExpectedSnippet_0 { code_snippet: c"function f() {\n  function counter(arg0, arg1) {\n    this.count = 17; this.x = arg0; this.y = arg1;\n  }\n  var c = new counter(3, 5);\n  return c.count + c.x + c.y;\n}; f()".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 25))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_39cc);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCreateClosure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                631,
            ),
            unique_ptr_39cc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test,
                >::internal_new_c160f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateClosure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 3] = [
            ExpectedSnippet_1 {
                code_snippet: c"function f(arg0) { return %MaxSmi(); }\nf()".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(
                            factory as *mut FactoryBase<Factory>,
                            Smi::kMaxValue,
                        ),
                    ),
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"function f(arg0) { return %IsArray(arg0) }\nf(undefined)".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"[1, 2, 3]".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"function f(arg0) { return %Add(arg0, 2) }\nf(1)".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 5),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20a0);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCallRuntime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                666,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                666,
            ),
            unique_ptr_20a0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test,
                >::internal_new_9e34b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallRuntime_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestBytecodeGraphBuilderGlobals(this as *mut RunBytecodeGraphBuilderTest, 0);
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b594);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderGlobals_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            unique_ptr_b594::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test,
                >::internal_new_15cac());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestBytecodeGraphBuilderGlobals(this as *mut RunBytecodeGraphBuilderTest, 1);
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_470c);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderGlobals_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                688,
            ),
            unique_ptr_470c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test,
                >::internal_new_8e2c8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderGlobals_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(mythria): tests for ToObject. Needs ForIn.
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb31);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderToObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                690,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                690,
            ),
            unique_ptr_cb31::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test,
                >::internal_new_ab46e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 8] = [
            ExpectedSnippet_0 {
                code_snippet: c"var a = 'val'; var obj = {[a] : 10}; return obj.val;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var a = 20; var obj = {[a] : 10}; return obj['20'];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var a = 20; var obj = {[a] : 10}; return obj[20];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var a = {val:23}; var obj = {[a] : 10}; return obj[a];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var a = {val:23}; var obj = {[a] : 10}; return obj['[object Object]'];".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var a = {toString : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var a = {valueOf : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet:
                    c"var a = {[Symbol.toPrimitive] : function() { return 'x'}};\nvar obj = {[a] : 10};\nreturn obj.x;"
                        .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ba2);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderToName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                694,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                694,
            ),
            unique_ptr_8ba2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test,
                >::internal_new_dfff0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderToName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 6] = [
            ExpectedSnippet_1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return !p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"abc".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_06f7);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderLogicalNot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                735,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                735,
            ),
            unique_ptr_06f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test,
                >::internal_new_24846());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLogicalNot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 5] = [
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"object".as_ptr(),
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"undefined".as_ptr(),
                    )),
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"number".as_ptr(),
                    )),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"boolean".as_ptr(),
                    )),
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"string".as_ptr(),
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"abc".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1d6);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTypeOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                761,
            ),
            unique_ptr_f1d6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test,
                >::internal_new_34354());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTypeOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 11] = [
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'number';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.1),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'string';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.1),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'string';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"string".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'string';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'undefined';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'object';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'object';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'function';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'symbol';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'symbol';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"string".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return typeof p1 === 'other';".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.1),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7d2);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCompareTypeOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                788,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                788,
            ),
            unique_ptr_c7d2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test,
                >::internal_new_880e9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompareTypeOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 14] = [
            ExpectedSnippet_1 {
                code_snippet: c"return ++p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 11),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1++;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1++ + 10;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        15.23,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        5.23,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return 20 + ++p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        27.23,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        6.23,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return --p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        9.8,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        10.8,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1--;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        10.8,
                    )),
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                        factory as *mut FactoryBase<Factory>,
                        10.8,
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1-- + 10;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return 20 + --p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 29),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1.val--;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return ++p1['val'];".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 11),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return ++p1[1];".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 11),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({1 : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c" function inner() { return p1 } return --p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 9),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c" function inner() { return p1 } return p1--;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return ++p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::internal_nan_value_cf2f3(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"String".as_ptr(),
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_917d);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCountOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                830,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                830,
            ),
            unique_ptr_917d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test,
                >::internal_new_a4f9b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCountOperation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 6] = [
            ExpectedSnippet_1 {
                code_snippet: c"return delete p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"delete p1.val; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"delete p1.name; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10, name:'abc'})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"'use strict'; return delete p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"'use strict'; delete p1.val; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"'use strict'; delete p1.name; return p1.val;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10, name:'abc'})".as_ptr(),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ce3);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                876,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                876,
            ),
            unique_ptr_9ce3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test,
                >::internal_new_e7944());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 10] = [ExpectedSnippet_0 { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {return delete obj;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"function f() {return delete this;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {return delete obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {'use strict'; return delete obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {delete obj.val; return obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"var obj = {val : 10, type : 'int'};function f() {'use strict'; delete obj.val; return obj.val;};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"var obj = {1 : 10, 2 : 20};function f() { return delete obj[1]; };".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"var obj = {1 : 10, 2 : 20};function f() { 'use strict';  return delete obj[1];};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"obj = {1 : 10, 2 : 20};function f() { delete obj[1]; return obj[2];};".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20))] }, ExpectedSnippet_0 { code_snippet: c"function f() {  var obj = {1 : 10, 2 : 20};  function inner() { return obj[1]; };  return delete obj[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s %s({});".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc93);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderDeleteGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                907,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                907,
            ),
            unique_ptr_bc93::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test,
                >::internal_new_cdff8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        // TODO(mythria): Add more tests when we have support for LdaLookupSlot.
        let function_prologue: *const i8 =
            c"var f;var x = 1;y = 10;var obj = {val:10};var z = 30;function f1() {  var z = 20;  eval(\"function t() {"
                .as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t; t();\");}f1();".as_ptr();
        let mut snippets: [ExpectedSnippet_0; 2] = [
            ExpectedSnippet_0 {
                code_snippet: c"return delete y;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<True>(
                    FactoryBase::<Factory>::internal_true_value_175bd(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return delete z;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<False>(
                    FactoryBase::<Factory>::internal_false_value_4ebcb(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        function_prologue,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        function_epilogue
                    ),
                );
                let mut tester =
                    BytecodeGraphTester::new(isolate, __Cr_array_b7f31::<i8, 1024>::data(script), c"t".as_ptr());
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_395e);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderDeleteLookupSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                957,
            ),
            unique_ptr_395e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test,
                >::internal_new_1ab09());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDeleteLookupSlot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let function_prologue: *const i8 = c"var f;var x = 12;y = 10;var obj = {val:3.1414};var z = 30;function f1() {  var z = 20;  eval(\"function t() {".as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t; t();\");}f1();".as_ptr();
        let mut snippets: [ExpectedSnippet_0; 6] = [
            ExpectedSnippet_0 {
                code_snippet: c"return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 12.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return obj.val;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 3.1414),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return typeof x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"number".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return typeof dummy;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"undefined".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"x = 23; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 23.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; obj.val = 23.456; return obj.val;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 23.456),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        function_prologue,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        function_epilogue
                    ),
                );
                let mut tester =
                    BytecodeGraphTester::new(isolate, __Cr_array_b7f31::<i8, 1024>::data(script), c"t".as_ptr());
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_347d);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderLookupSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                993,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                993,
            ),
            unique_ptr_347d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test,
                >::internal_new_c608b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        // Testing with eval called in the current context.
        let inner_eval_prologue: *const i8 = c"var x = 0; function inner() {".as_ptr();
        let inner_eval_epilogue: *const i8 = c"}; return inner();".as_ptr();
        let mut inner_eval_snippets: [ExpectedSnippet_0; 3] = [
            ExpectedSnippet_0 {
                code_snippet: c"eval(''); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const inner_eval_snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        inner_eval_prologue,
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        inner_eval_epilogue,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *inner_eval_snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
        // Testing with eval called in a parent context.
        let outer_eval_prologue: *const i8 = rt::EMPTY.as_ptr();
        let outer_eval_epilogue: *const i8 = c"function inner() { return x; }; return inner();".as_ptr();
        let mut outer_eval_snippets: [ExpectedSnippet_0; 3] = [
            ExpectedSnippet_0 {
                code_snippet: c"var x = 0; eval('');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; var x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const outer_eval_snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        outer_eval_prologue,
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        outer_eval_epilogue,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *outer_eval_snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_83de);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderLookupContextSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1032,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1032,
            ),
            unique_ptr_83de::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test,
                >::internal_new_4c91c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupContextSlot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        // Testing with eval called in the current context.
        let inner_eval_prologue: *const i8 = c"x = 0; function inner() {".as_ptr();
        let inner_eval_epilogue: *const i8 = c"}; return inner();".as_ptr();
        let mut inner_eval_snippets: [ExpectedSnippet_0; 3] = [
            ExpectedSnippet_0 {
                code_snippet: c"eval(''); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; eval('var x = 1'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const inner_eval_snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        inner_eval_prologue,
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        inner_eval_epilogue,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut inner_eval_snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *inner_eval_snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
        // Testing with eval called in a parent context.
        let outer_eval_prologue: *const i8 = rt::EMPTY.as_ptr();
        let outer_eval_epilogue: *const i8 = c"function inner() { return x; }; return inner();".as_ptr();
        let mut outer_eval_snippets: [ExpectedSnippet_0; 3] = [
            ExpectedSnippet_0 {
                code_snippet: c"x = 0; eval('');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 1.0),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; x = 0; eval('var x = 1');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 0.0),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const outer_eval_snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s %s %s } ; %s() ;".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        outer_eval_prologue,
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        outer_eval_epilogue,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut outer_eval_snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *outer_eval_snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dde);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderLookupGlobalSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1083,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1083,
            ),
            unique_ptr_1dde::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test,
                >::internal_new_3aaf0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupGlobalSlot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let function_prologue: *const i8 = c"var f;var x = 12;y = 10;var obj = {val:3.1414};var z = 30;function f1() {  var z = 20;  eval(\"function t() {".as_ptr();
        let function_epilogue: *const i8 = c"        }; f = t; t();\");}f1();".as_ptr();
        let mut snippets: [ExpectedSnippet_0; 4] = [ExpectedSnippet_0 { code_snippet: c"var y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 12.0))] }, ExpectedSnippet_0 { code_snippet: c"var y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return typeof x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"number".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return x = 23;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 23.0))] }, ExpectedSnippet_0 { code_snippet: c"'use strict';y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;y = 2.3;return obj.val = 23.456;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 23.456))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 3072>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<3072>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(
                        function_prologue,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        function_epilogue
                    ),
                );
                let mut tester =
                    BytecodeGraphTester::new(isolate, __Cr_array_b7f31::<i8, 3072>::data(script), c"t".as_ptr());
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a8c);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderLookupSlotWide".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1134,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1134,
            ),
            unique_ptr_6a8c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test,
                >::internal_new_d389c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLookupSlotWide_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 3] = [
            ExpectedSnippet_0 {
                code_snippet: c"g = function(){ return 2 }; eval(''); return g();".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(2), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"g = function(){ return 2 }; eval('g = function() {return 3}');\nreturn g();".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(3), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet:
                    c"g = { x: function(){ return this.y }, y: 20 };\neval('g = { x: g.x, y: 30 }');\nreturn g.x();"
                        .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(30),
                    isolate,
                ))],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f4b7_df4b7);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCallLookupSlot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1174,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1174,
            ),
            __Cr_unique_ptr_f4b7_df4b7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test,
                >::internal_new_60178());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCallLookupSlot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 16] = [
            ExpectedSnippet_0 {
                code_snippet: c"return eval('1;');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(1), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return eval('100 * 20;');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(2000),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; return eval('x + 20;');".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(30),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; eval('x = 33;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(33),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; var x = 20; var z = 0;\neval('var x = 33; z = x;'); return x + z;"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(53),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"eval('var x = 33;'); eval('var y = x + 20'); return x + y;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(86),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 1; eval('for(i = 0; i < 10; i++) x = x + 1;'); return x".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(11),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; eval('var x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(20),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 1; eval('\"use strict\"; var x = 2;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(1), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; var x = 1; eval('var x = 2;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(1), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; eval('x + 20;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"number".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"eval('var y = 10;'); return typeof unallocated;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"undefined".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; eval('var y = 10;'); return typeof unallocated;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"undefined".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"eval('var x = 10;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"number".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = {}; eval('var x = 10;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"number".as_ptr(),
                    ),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"'use strict'; var x = {}; eval('var x = 10;'); return typeof x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"object".as_ptr(),
                    ),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e57);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1200,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1200,
            ),
            unique_ptr_7e57::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test,
                >::internal_new_82c93());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_1; 3] = [
            ExpectedSnippet_1 {
                code_snippet: c"var x = 10; return eval('x + p1;');".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(30), isolate)),
                    Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(20), isolate)),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"var x = 10; eval('p1 = x;'); return p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(10), isolate)),
                    Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(20), isolate)),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"var a = 10;function inner() { return eval('a + p1;');}return inner();".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(30), isolate)),
                    Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(20), isolate)),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8245);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderEvalParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1246,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1246,
            ),
            unique_ptr_8245::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test,
                >::internal_new_e5a7f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalParams_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 2] = [ExpectedSnippet_0 { code_snippet: c"function add_global() { eval('function f() { z = 33; }; f()'); };function f() { add_global(); return z; }; f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(33), isolate))] }, ExpectedSnippet_0 { code_snippet: c"function add_global() {\n eval('\"use strict\"; function f() { y = 33; };      try { f() } catch(e) {}');\n}\nfunction f() { add_global(); return typeof y; } f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"undefined".as_ptr()))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01b7);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderEvalGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1272,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1272,
            ),
            unique_ptr_01b7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test,
                >::internal_new_9570d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderEvalGlobal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

pub unsafe fn get_compare_result(
    isolate: *mut Isolate,
    opcode: Token_Value,
    lhs_value: DirectHandle<Object>,
    rhs_value: DirectHandle<Object>,
) -> bool {
    match opcode {
        Token::kEq => Maybe::<bool>::v8_FromJust_d919d(&mut Object::Equals(isolate, lhs_value, rhs_value)),
        Token::kNotEq => !Maybe::<bool>::v8_FromJust_d919d(&mut Object::Equals(isolate, lhs_value, rhs_value)),
        Token::kEqStrict => {
            Object::StrictEquals(lhs_value.internal_op_deref_const_1a7e3(), rhs_value.internal_op_deref_const_1a7e3())
        }
        Token::kNotEqStrict => {
            !Object::StrictEquals(lhs_value.internal_op_deref_const_1a7e3(), rhs_value.internal_op_deref_const_1a7e3())
        }
        Token::kLessThan => Maybe::<bool>::v8_FromJust_d919d(&mut Object::LessThan(isolate, lhs_value, rhs_value)),
        Token::kLessThanEq => {
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::LessThanOrEqual(isolate, lhs_value, rhs_value))
        }
        Token::kGreaterThan => {
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::GreaterThan(isolate, lhs_value, rhs_value))
        }
        Token::kGreaterThanEq => {
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::GreaterThanOrEqual(isolate, lhs_value, rhs_value))
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn get_code_snippet(opcode: Token_Value) -> *const i8 {
    match opcode {
        Token::kEq => c"return p1 == p2;".as_ptr(),
        Token::kNotEq => c"return p1 != p2;".as_ptr(),
        Token::kEqStrict => c"return p1 === p2;".as_ptr(),
        Token::kNotEqStrict => c"return p1 !== p2;".as_ptr(),
        Token::kLessThan => c"return p1 < p2;".as_ptr(),
        Token::kLessThanEq => c"return p1 <= p2;".as_ptr(),
        Token::kGreaterThan => c"return p1 > p2;".as_ptr(),
        Token::kGreaterThanEq => c"return p1 >= p2;".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut lhs_values: [Handle<Object>; 5] = [
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
            ),
            Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                3.45,
            )),
            Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"abc".as_ptr(),
            )),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, SMI_MAX),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, SMI_MIN),
            ),
        ];
        let mut rhs_values: [Handle<Object>; 7] = [
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
            ),
            Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"10".as_ptr(),
            )),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20),
            ),
            Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"abc".as_ptr(),
            )),
            Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(
                factory as *mut FactoryBase<Factory>,
                3.45,
            )),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, SMI_MAX),
            ),
            Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, SMI_MIN),
            ),
        ];
        let mut i: usize = 0;
        while i < rt::len(kCompareOperators.p()) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1, p2) { %s }\n%s({}, {});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        get_code_snippet(*(kCompareOperators.p() as *const Token_Value).add(i)),
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let mut j: usize = 0;
                while j < rt::len(&raw const lhs_values) {
                    let mut k: usize = 0;
                    while k < rt::len(&raw const rhs_values) {
                        let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                            BytecodeGraphCallable_Handle_Object_Handle_Object::call(
                                &raw mut callable,
                                *(&raw mut lhs_values as *mut Handle<Object>).add(j),
                                *(&raw mut rhs_values as *mut Handle<Object>).add(k),
                            )
                            .ToHandleChecked(),
                        );
                        let result = get_compare_result(
                            isolate,
                            *(kCompareOperators.p() as *const Token_Value).add(i),
                            DirectHandle::<Object>::internal_new_T_674_f08ef(
                                *(&raw mut lhs_values as *mut Handle<Object>).add(j),
                            ),
                            DirectHandle::<Object>::internal_new_T_674_f08ef(
                                *(&raw mut rhs_values as *mut Handle<Object>).add(k),
                            ),
                        );
                        rt::check!(
                            Object::SameValue(
                                return_value.internal_op_deref_const_1a7e3(),
                                Tagged_Object::new_TaggedImpl_1_usize(
                                    FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                                        factory as *mut FactoryBase<Factory>,
                                        result
                                    )
                                    .internal_op_deref_const_a21ff()
                                    .base
                                    .base
                                )
                            ),
                            V8_Fatal,
                            c"Object::SameValue(*return_value, *factory->ToBoolean(result))"
                        );
                        k = k.wrapping_add(1);
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f65);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1344,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1344,
            ),
            unique_ptr_2f65::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test,
                >::internal_new_7733c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCompare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_2; 8] = [
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"val".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"[]".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"length".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"[]".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"toString".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"toString".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"abc".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({10 : 'val'})".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: c"return p2 in p1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({10 : 'val'})".as_ptr(),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1, p2) { %s }\n%s({}, {});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_2).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 0),
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 1),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_2::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_2).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e25);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTestIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1377,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1377,
            ),
            unique_ptr_7e25::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test,
                >::internal_new_4419f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestIn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 3] = [
            ExpectedSnippet_1 {
                code_snippet: c"return p1 instanceof Object;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                        this as *mut TestWithNativeContext,
                        c"({val : 10})".as_ptr(),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return p1 instanceof String;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::MakeString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"string".as_ptr(),
                    )),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"var cons = function() {};var obj = new cons();return obj instanceof cons;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                        factory as *mut FactoryBase<Factory>,
                    )),
                    Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                        factory as *mut FactoryBase<Factory>,
                    )),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s(p1) { %s }\n%s({});".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75e0);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTestInstanceOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1417,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1417,
            ),
            unique_ptr_75e0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test,
                >::internal_new_23279());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTestInstanceOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 4] = [ExpectedSnippet_0 { code_snippet: c"var a = 1; try { a = 2 } catch(e) { a = 3 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(2), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a; try { undef.x } catch(e) { a = 2 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(2), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a; try { throw 1 } catch(e) { a = e + 2 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(3), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a; try { throw 1 } catch(e) { a = e + 2 };       try { throw a } catch(e) { a = e + 3 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(6), isolate))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f48f);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTryCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1445,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1445,
            ),
            unique_ptr_f48f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test,
                >::internal_new_83eb1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryCatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 6] = [ExpectedSnippet_0 { code_snippet: c"var a = 1; try { a = a + 1; } finally { a = a + 2; }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(4), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a = 1; try { a = 2; return 23; } finally { a = 3 }; return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(23), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a = 1; try { a = 2; throw 23; } finally { return a; };".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(2), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; break; } finally { a = 3; }} return a + i;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(13), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a = 1; for (var i = 10; i < 20; i += 5) {  try { a = 2; continue; } finally { a = 3; }} return a + i;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(23), isolate))] }, ExpectedSnippet_0 { code_snippet: c"var a = 1; try { a = 2;  try { a = 3; throw 23; } finally { a = 4; }} catch(e) { a = a + e; } return a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(27), isolate))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad50);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTryFinally1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1472,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1472,
            ),
            unique_ptr_ad50::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test,
                >::internal_new_308d2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0_const_i8_ptr; 2] = [
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"var a = 1; try { a = 2; throw 23; } finally { a = 3 }; return a;".as_ptr(),
                return_value_and_parameters: [c"Uncaught 23".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"var a = 1; try { a = 2; throw 23; } finally { throw 42; };".as_ptr(),
                return_value_and_parameters: [c"Uncaught 42".as_ptr()],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0_const_i8_ptr).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let message = Message::Get(Local::<Message>::op_arrow(&BytecodeGraphTester::CheckThrowsReturnMessage(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    (*(&raw mut snippets as *mut ExpectedSnippet_0_const_i8_ptr).add(i))
                        .compiler_return_value_const_1e261(),
                );
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<String_>::op_arrow(&raw const message) as *const Value,
                        crate::include::v8_isolate::Isolate::GetCurrentContext(
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform
                            )
                        ),
                        Local::<Value>::new_T_373::<String_>(expected_string)
                    )),
                    V8_Fatal,
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ecb);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderTryFinally2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1508,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1508,
            ),
            unique_ptr_3ecb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test,
                >::internal_new_ebf0b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderTryFinally2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // TODO(mythria): Add more tests when real try-catch and deoptimization
        // information are supported.
        let mut snippets: [ExpectedSnippet_0_const_i8_ptr; 5] = [
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"throw undefined;".as_ptr(),
                return_value_and_parameters: [c"Uncaught undefined".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"throw 1;".as_ptr(),
                return_value_and_parameters: [c"Uncaught 1".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"throw 'Error';".as_ptr(),
                return_value_and_parameters: [c"Uncaught Error".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"throw 'Error1'; throw 'Error2'".as_ptr(),
                return_value_and_parameters: [c"Uncaught Error1".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"var a = true; if (a) { throw 'Error'; }".as_ptr(),
                return_value_and_parameters: [c"Uncaught Error".as_ptr()],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0_const_i8_ptr).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let message = Message::Get(Local::<Message>::op_arrow(&BytecodeGraphTester::CheckThrowsReturnMessage(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    (*(&raw mut snippets as *mut ExpectedSnippet_0_const_i8_ptr).add(i))
                        .compiler_return_value_const_1e261(),
                );
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<String_>::op_arrow(&raw const message) as *const Value,
                        crate::include::v8_isolate::Isolate::GetCurrentContext(
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform
                            )
                        ),
                        Local::<Value>::new_T_373::<String_>(expected_string)
                    )),
                    V8_Fatal,
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff0e);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1532,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1532,
            ),
            unique_ptr_ff0e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test,
                >::internal_new_43ad4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderThrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 3] = [ExpectedSnippet_0 { code_snippet: c"var x = 'outer';function f() { 'use strict'; {   let x = 'inner';   (function() {x}); }return(x);}f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"outer".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var x = 'outer';function f() { 'use strict'; {   let x = 'inner ';   var innerFunc = function() {return x}; }return(innerFunc() + x);}f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"inner outer".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var x = 'outer';function f() { 'use strict'; {   let x = 'inner ';   var innerFunc = function() {return x;};   {     let x = 'innermost ';     var innerMostFunc = function() {return x + innerFunc();};   }   x = 'inner_changed '; } return(innerMostFunc() + x);}f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"innermost inner_changed outer".as_ptr()))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s".as_ptr(),
                    rt::va!((*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet),
                );
                let mut tester =
                    BytecodeGraphTester::new(isolate, __Cr_array_b7f31::<i8, 1024>::data(script), c"f".as_ptr());
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, c"f".as_ptr());
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82dc);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1559,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1559,
            ),
            unique_ptr_82dc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test,
                >::internal_new_1a17c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 4] = [ExpectedSnippet_1 { code_snippet: c"function Outer() {  var outerVar = 2;  function Inner(innerArg) {    this.innerFunc = function () {     return outerVar * innerArg;    };  };  this.getInnerFunc = function GetInner() {     return new Inner(3).innerFunc;   }}var f = new Outer().getInnerFunc();f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 6)), Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_1 { code_snippet: c"function Outer() {  var outerVar = 2;  function Inner(innerArg) {    this.innerFunc = function () {     outerVar = innerArg; return outerVar;    };  };  this.getInnerFunc = function GetInner() {     return new Inner(10).innerFunc;   }}var f = new Outer().getInnerFunc();f();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_1 { code_snippet: c"function testOuter(outerArg) { this.testinnerFunc = function testInner(innerArg) {   return innerArg + outerArg; }}var f = new testOuter(10).testinnerFunc;f(0);".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 14)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4))] }, ExpectedSnippet_1 { code_snippet: c"function testOuter(outerArg) { var outerVar = outerArg * 2; this.testinnerFunc = function testInner(innerArg) {   outerVar = outerVar + innerArg; return outerVar; }}var f = new testOuter(10).testinnerFunc;f(0);".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 24)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s".as_ptr(),
                    rt::va!((*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet),
                );
                let mut tester =
                    BytecodeGraphTester::new(isolate, __Cr_array_b7f31::<i8, 1024>::data(script), c"*".as_ptr());
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(&raw mut callable, &raw mut tester, c"f".as_ptr());
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_68bd);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderLoadContextNoCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1614,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1614,
            ),
            unique_ptr_68bd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test,
                >::internal_new_48621());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderLoadContextNoCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 6] = [
            ExpectedSnippet_0 {
                code_snippet: c"function f() {return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"function f(a) {return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"function f() {'use strict'; return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"function f(a) {'use strict'; return arguments[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"function f(...restArgs) {return restArgs[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"function f(a, ...restArgs) {return restArgs[0];}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s\n%s();".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd30);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCreateArgumentsNoParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1678,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1678,
            ),
            unique_ptr_dd30::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test,
                >::internal_new_2c195());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArgumentsNoParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_3; 7] = [ExpectedSnippet_3 { code_snippet: c"function f(a, b, c) {return arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, c) {return arguments[3];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, c) { b = c; return arguments[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, c) {'use strict'; return arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, c) {'use strict'; return arguments[3];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, c) {'use strict'; b = c; return arguments[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function inline_func(a, b) { return arguments[0] }function f(a, b, c) {return inline_func(b, c) + arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 30))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s\n%s();".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet_3).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_1ed3);
                BytecodeGraphTester::GetCallable_Handle_Object_a796(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object_1ed3::call(
                        &raw mut callable,
                        ExpectedSnippet_3::parameter((&raw mut snippets as *mut ExpectedSnippet_3).add(i), 0),
                        ExpectedSnippet_3::parameter((&raw mut snippets as *mut ExpectedSnippet_3).add(i), 1),
                        ExpectedSnippet_3::parameter((&raw mut snippets as *mut ExpectedSnippet_3).add(i), 2),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_3::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_3).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_08ad);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCreateArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1707,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1707,
            ),
            unique_ptr_08ad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test,
                >::internal_new_f7215());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_3; 6] = [ExpectedSnippet_3 { code_snippet: c"function f(...restArgs) {return restArgs[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, ...restArgs) {return restArgs[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, b, ...restArgs) {return arguments[2];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, ...restArgs) { return restArgs[2];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function f(a, ...restArgs) { return arguments[0] + restArgs[1];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_3 { code_snippet: c"function inline_func(a, ...restArgs) { return restArgs[0] }function f(a, b, c) {return inline_func(b, c) + arguments[0];}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 31)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 30))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s\n%s();".as_ptr(),
                    rt::va!(
                        (*(&raw mut snippets as *mut ExpectedSnippet_3).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_1ed3);
                BytecodeGraphTester::GetCallable_Handle_Object_a796(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object_1ed3::call(
                        &raw mut callable,
                        ExpectedSnippet_3::parameter((&raw mut snippets as *mut ExpectedSnippet_3).add(i), 0),
                        ExpectedSnippet_3::parameter((&raw mut snippets as *mut ExpectedSnippet_3).add(i), 1),
                        ExpectedSnippet_3::parameter((&raw mut snippets as *mut ExpectedSnippet_3).add(i), 2),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_3::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_3).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_758f);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderCreateRestArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1752,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1752,
            ),
            unique_ptr_758f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test,
                >::internal_new_73c10());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderCreateRestArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 7] = [ExpectedSnippet_0 { code_snippet: c"return /abd/.exec('cccabbdd');".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"return /ab+d/.exec('cccabbdd')[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abbd".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;a = 3.1414;return /ab+d/.exec('cccabbdd')[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"abbd".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"return /ab+d/.exec('cccabbdd')[1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"return /AbC/i.exec('ssaBC')[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"aBC".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"return 'ssaBC'.match(/AbC/i)[0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"aBC".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"return 'ssaBCtAbC'.match(/(AbC)/gi)[1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"AbC".as_ptr()))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 4096>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<4096>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 4096>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6d95_66d95);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderRegExpLiterals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1794,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1794,
            ),
            __Cr_unique_ptr_6d95_66d95::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test,
                >::internal_new_eecda());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderRegExpLiterals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 10] = [ExpectedSnippet_0 { code_snippet: c"return [][0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] }, ExpectedSnippet_0 { code_snippet: c"return [1, 3, 2][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_0 { code_snippet: c"var a;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;a = 9.87;return [1, 3, 2][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3))] }, ExpectedSnippet_0 { code_snippet: c"return ['a', 'b', 'c'][2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"c".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var a = 100; return [a, a++, a + 2, a + 3][2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 103))] }, ExpectedSnippet_0 { code_snippet: c"var a = 100; return [a, ++a, a + 2, a + 3][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 101))] }, ExpectedSnippet_0 { code_snippet: c"var a = 9.2;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;a = 9.34;return [a, ++a, a + 2, a + 3][2];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 12.34))] }, ExpectedSnippet_0 { code_snippet: c"return [[1, 2, 3], ['a', 'b', 'c']][1][0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"a".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var t = 't'; return [[t, t + 'est'], [1 + t]][0][1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"test".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"var t = 't'; return [[t, t + 'est'], [1 + t]][1][0];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"1t".as_ptr()))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 4096>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<4096>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 4096>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4177);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderArrayLiterals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1822,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1822,
            ),
            unique_ptr_4177::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test,
                >::internal_new_6188c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderArrayLiterals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 18] = [
            ExpectedSnippet_0 { code_snippet: c"return { }.name;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>))] },
            ExpectedSnippet_0 { code_snippet: c"return { name: 'string', val: 9.2 }.name;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"string".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"var a;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\na = 1.23;\nreturn { name: 'string', val: 9.2 }.name;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"string".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"return { name: 'string', val: 9.2 }['name'];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"string".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 15; return { name: 'string', val: a }.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 15))] },
            ExpectedSnippet_0 { code_snippet: c"var a;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;a = 1.23;return { name: 'string', val: a }.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 1.23))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 15; var b = 'val'; return { name: 'string', val: a }[b];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 15))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 5; return { val: a, val: a + 1 }.val;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 6))] },
            ExpectedSnippet_0 { code_snippet: c"return { func: function() { return 'test' } }.func();".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"test".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"return { func(a) { return a + 'st'; } }.func('te');".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"test".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"return { get a() { return 22; } }.a;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 22))] },
            ExpectedSnippet_0 { code_snippet: c"var a = { get b() { return this.x + 't'; },\n          set b(val) { this.x = val + 's' } };\na.b = 'te';\nreturn a.b;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"test".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 123; return { 1: a }[1];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 123))] },
            ExpectedSnippet_0 { code_snippet: c"return Object.getPrototypeOf({ __proto__: null });".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(factory as *mut FactoryBase<Factory>))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 'test'; return { [a]: 1 }.test;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 'test'; return { b: a, [a]: a + 'ing' }['test']".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"testing".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"var a = 'proto_str';\nvar b = { [a]: 1, __proto__: { var : a } };\nreturn Object.getPrototypeOf(b).var".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"proto_str".as_ptr()))] },
            ExpectedSnippet_0 { code_snippet: c"var n = 'name';\nreturn { [n]: 'val', get a() { return 987 } }['a'];".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 987))] },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 4096>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<4096>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 4096>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f7f);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderObjectLiterals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1857,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1857,
            ),
            unique_ptr_1f7f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test,
                >::internal_new_db94b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderObjectLiterals_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 14] = [ExpectedSnippet_1 { code_snippet: c"if (p1 > 1) return 1;\nreturn -1;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 > 1) return 1;\nreturn -1;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 > 1) { return 1; } else { return -1; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 > 1) { return 1; } else { return -1; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 > 50) {\n  return 1;\n} else if (p1 < 10) {\n   return 10;\n} else {\n   return -10;\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 51))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 > 50) {\n  return 1;\n} else if (p1 < 10) {\n   return 10;\n} else {\n   return 100;\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 9))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 > 50) {\n  return 1;\n} else if (p1 < 10) {\n   return 10;\n} else {\n   return 100;\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -2)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -11))] }, ExpectedSnippet_1 { code_snippet: c"if (p1 >= 0) {\n   if (p1 > 10) { return 2; } else { return 1; }\n} else {\n   if (p1 < -10) { return -2; } else { return -1; }\n}".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -10))] }, ExpectedSnippet_1 { code_snippet: c"var b = 20, c;if (p1 >= 0) {\n   if (b > 0) { c = 2; } else { c = 3; }\n} else {\n   if (b < -10) { c = -2; } else { c = -1; }\n}return c;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1))] }, ExpectedSnippet_1 { code_snippet: c"var b = 20, c = 10;if (p1 >= 0) {\n   if (b < 0) { c = 2; }\n} else {\n   if (b < -10) { c = -2; } else { c = -1; }\n}return c;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_1 { code_snippet: c"var x = 2, a = 10, b = 20, c, d;x = 0;if (a) {\n   b = x;   if (b > 0) { c = 2; } else { c = 3; }\n   x = 4; d = 2;} else {\n   d = 3;\n}x = d;function f1() {x}return x + c;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 5)), Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa7a);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderIf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1914,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                1914,
            ),
            unique_ptr_aa7a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test>>(
                    TestFactoryImpl::<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test>::internal_new_1898f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_1; 4] = [
            ExpectedSnippet_1 {
                code_snippet: c"return (p1 > 1) ? 1 : -1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return (p1 > 1) ? 1 : -1;".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return (p1 > 50) ? 1 : ((p1 < 10) ? 10 : -10);".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: c"return (p1 > 50) ? 1 : ((p1 < 10) ? 10 : -10);".as_ptr(),
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -10),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 20),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ebbd);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderConditionalOperator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2021,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2021,
            ),
            unique_ptr_ebbd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test,
                >::internal_new_757e5c6f4e112d9f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConditionalOperator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let switch_code: *const i8 = c"switch (p1) {\n  case 1: return 0;\n  case 2: return 1;\n  case 3:\n  case 4: return 2;\n  case 9: break;\n  default: return 3;\n}\nreturn 9;".as_ptr();
        let mut snippets: [ExpectedSnippet_1; 7] = [
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 9),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 9),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 5),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 6),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7720);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2049,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2049,
            ),
            unique_ptr_7720::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test,
                >::internal_new_76208());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let switch_code: *const i8 = c"var x = 10;switch (p1) {\n  case 1: x = 0;\n  case 2: x = 1;\n  case 3:\n  case 4: x = 2; break;\n  case 5: x = 3;\n  case 9: break;\n  default: x = 4;\n}\nreturn x;".as_ptr();
        let mut snippets: [ExpectedSnippet_1; 7] = [
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 5),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 9),
                    ),
                ],
            },
            ExpectedSnippet_1 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 4),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 6),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1) { %s };\n%s(0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_1).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_1::parameter((&raw mut snippets as *mut ExpectedSnippet_1).add(i), 0),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_1::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_1).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3249);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderSwitchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2094,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2094,
            ),
            unique_ptr_3249::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test,
                >::internal_new_af195());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderSwitchMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let switch_code: *const i8 = c"switch (p1) {\n  case 0: {    switch (p2) { case 0: return 0; case 1: return 1; case 2: break; }\n    return -1;  }\n  case 1: {    switch (p2) { case 0: return 2; case 1: return 3; }\n  }\n  case 2: break;  }\nreturn -2;".as_ptr();
        let mut snippets: [ExpectedSnippet_2; 8] = [
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 3),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                ],
            },
            ExpectedSnippet_2 {
                code_snippet: switch_code,
                return_value_and_parameters: [
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, -2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2),
                    ),
                    Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                        FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0),
                    ),
                ],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 2048>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<2048>(script),
                    c"function %s(p1, p2) { %s };\n%s(0, 0);".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_2).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 2048>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable_Handle_Object_Handle_Object);
                BytecodeGraphTester::GetCallable_Handle_Object_Handle_Object(
                    &raw mut callable,
                    &raw mut tester,
                    kFunctionName.p() as *const i8,
                );
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable_Handle_Object_Handle_Object::call(
                        &raw mut callable,
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 0),
                        ExpectedSnippet_2::parameter((&raw mut snippets as *mut ExpectedSnippet_2).add(i), 1),
                    )
                    .ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        ExpectedSnippet_2::compiler_return_value_const_46d35(
                            (&raw mut snippets as *mut ExpectedSnippet_2).add(i)
                        )
                        .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd89);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderNestedSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2141,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2141,
            ),
            unique_ptr_fd89::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test,
                >::internal_new_2b43d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderNestedSwitch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 2] = [ExpectedSnippet_0 { code_snippet: c"var x = 0;\nmy_heart: {\n  x = x + 1;\n  break my_heart;\n  x = x + 2;\n}\nreturn x;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\noutta_here: {\n  for (var x = 0; x < 10; ++x) {\n    for (var y = 0; y < 3; ++y) {\n      ++sum;\n      if (x + y == 12) { break outta_here; }\n    }\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 3e01))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa02);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderBreakableBlocks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2199,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2199,
            ),
            unique_ptr_fa02::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test,
                >::internal_new_fb61d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderBreakableBlocks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 6] = [ExpectedSnippet_0 { code_snippet: c"var x = 1; while (x < 1) { x *= 100; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1, y = 0; while (x < 7) { y += x * x; x += 1; } return y;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 91))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1; while (true) { x += 1; if (x == 10) break; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 10))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1; while (false) { x += 1; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_0 { code_snippet: c"var x = 0;\nwhile (true) {\n  while (x < 10) {\n    x = x * x + 1;\n  }  x += 1;\n  break;\n}\nreturn x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 27))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1, y = 0;\nwhile (x < 7) {\n  x += 1;\n  if (x == 2) continue;\n  if (x == 3) continue;\n  y += x * x;\n  if (x == 4) break;\n}\nreturn y;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 16))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df14);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderWhile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2237,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2237,
            ),
            unique_ptr_df14::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test,
                >::internal_new_aec02());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWhile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 5] = [ExpectedSnippet_0 { code_snippet: c"var x = 1; do { x *= 100; } while (x < 100); return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1; do { x = x * x + 1; } while (x < 7) return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 26))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1; do { x += 1; } while (false); return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet_0 { code_snippet: c"var x = 1, y = 0;\ndo {\n  x += 1;\n  if (x == 2) continue;\n  if (x == 3) continue;\n  y += x * x;\n  if (x == 4) break;\n} while (x < 7);\nreturn y;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 16))] }, ExpectedSnippet_0 { code_snippet: c"var x = 0, sum = 0;\ndo {\n  do {\n    ++sum;\n    ++x;\n  } while (sum < 1 || x < 2)\n  do {\n    ++x;\n  } while (x < 1)\n} while (sum < 3)\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, 3.0))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32fb);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderDo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2283,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2283,
            ),
            unique_ptr_32fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test>>(
                    TestFactoryImpl::<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test>::internal_new_e56d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 11] = [ExpectedSnippet_0 { code_snippet: c"for (var x = 0;; x = 2 * x + 1) { if (x > 10) return x; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 15))] }, ExpectedSnippet_0 { code_snippet: c"for (var x = 0; true; x = 2 * x + 1) { if (x > 100) return x; }".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 127))] }, ExpectedSnippet_0 { code_snippet: c"for (var x = 0; false; x = 2 * x + 1) { if (x > 100) return x; } return 0;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_0 { code_snippet: c"for (var x = 0; x < 200; x = 2 * x + 1) { x = x; } return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 255))] }, ExpectedSnippet_0 { code_snippet: c"for (var x = 0; x < 200; x = 2 * x + 1) {} return x;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 255))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var x = 0; x < 200; x += 1) {\n  if (x % 2) continue;\n  if (sum > 10) break;\n  sum += x;\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 12))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var w = 0; w < 2; w++) {\n  for (var x = 0; x < 200; x += 1) {\n    if (x % 2) continue;\n    if (x > 4) break;\n    sum += x + w;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 15))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var w = 0; w < 2; w++) {\n  if (w == 1) break;\n  for (var x = 0; x < 200; x += 1) {\n    if (x % 2) continue;\n    if (x > 4) break;\n    sum += x + w;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 6))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var w = 0; w < 3; w++) {\n  if (w == 1) continue;\n  for (var x = 0; x < 200; x += 1) {\n    if (x % 2) continue;\n    if (x > 4) break;\n    sum += x + w;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 18))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var x = 1; x < 10; x += 2) {\n  for (var y = x; y < x + 2; y++) {\n    sum += y * y;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 385))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var x = 0; x < 5; x++) {\n  for (var y = 0; y < 5; y++) {\n    ++sum;\n  }\n}\nfor (var x = 0; x < 5; x++) {\n  for (var y = 0; y < 5; y++) {\n    ++sum;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 50))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21e7);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2329,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2329,
            ),
            unique_ptr_21e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test>>(
                    TestFactoryImpl::<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test>::internal_new_c5818(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 8] = [ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nvar empty = null;\nfor (var x in empty) { sum++; }\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 100;\nvar empty = 1;\nfor (var x in empty) { sum++; }\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 100))] }, ExpectedSnippet_0 { code_snippet: c"for (var x in [ 10, 20, 30 ]) {}\nreturn 2;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet_0 { code_snippet: c"var last = 0;\nfor (var x in [ 10, 20, 30 ]) {\n  last = x;\n}\nreturn +last;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 2))] }, ExpectedSnippet_0 { code_snippet: c"var first = -1;\nfor (var x in [ 10, 20, 30 ]) {\n  first = +x;\n  if (first > 0) break;\n}\nreturn first;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 1))] }, ExpectedSnippet_0 { code_snippet: c"var first = -1;\nfor (var x in [ 10, 20, 30 ]) {\n  if (first >= 0) continue;\n  first = x;\n}\nreturn +first;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 0))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var x in [ 10, 20, 30 ]) {\n  for (var y in [ 11, 22, 33, 44, 55, 66, 77 ]) {\n    sum += 1;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 21))] }, ExpectedSnippet_0 { code_snippet: c"var sum = 0;\nfor (var x in [ 10, 20, 30 ]) {\n  for (var y in [ 11, 22, 33, 44, 55, 66, 77 ]) {\n    if (sum == 7) break;\n    if (sum == 6) continue;\n    sum += 1;\n  }\n}\nreturn sum;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, 6))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a326);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderForIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2420,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2420,
            ),
            unique_ptr_a326::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test,
                >::internal_new_cc8e7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForIn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 12] = [ExpectedSnippet_0 { code_snippet: c"  var r = 0;\n  for (var a of [0,6,7,9]) { r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(22), isolate))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  for (var a of 'foobar') { r = a + r; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"raboof".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var a = [1, 2, 3];\n  a.name = 4;\n  var r = 0;\n  for (var x of a) { r += x; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(6), isolate))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[0]; r += a; } return r;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"123".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data[2]; r += a; } return r;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"12undefined".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var data = [1, 2, 3]; \n  for (a of data) { delete data; r += a; } return r;".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"123".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') break;\n    r += a;\n  }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"foo".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var input = 'foobar';\n  for (var a of input) {\n    if (a == 'b') continue;\n    r += a;\n  }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"fooar".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[2] = 567; r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"125674".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[4] = 567; r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"1234567".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var data = [1, 2, 3, 4]; \n  for (a of data) { data[5] = 567; r += a; }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"1234undefined567".as_ptr()))] }, ExpectedSnippet_0 { code_snippet: c"  var r = '';\n  var obj = new Object();\n  obj[Symbol.iterator] = function() { return {\n    index: 3,\n    data: ['a', 'b', 'c', 'd'],    next: function() {      return {        done: this.index == -1,\n        value: this.index < 0 ? undefined : this.data[this.index--]\n      }\n    }\n    }}\n  for (a of obj) { r += a }\n  return r;\n".as_ptr(), return_value_and_parameters: [Handle::<Object>::new_T_172::<crate::src::objects::string::String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"dcba".as_ptr()))] }];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_125b);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderForOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2489,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2489,
            ),
            unique_ptr_125b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test,
                >::internal_new_c149f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderForOf_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestJumpWithConstantsAndWideConstants(this as *mut RunBytecodeGraphBuilderTest, 0);
    }
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_220d);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpWithConstantsAndWideConstants_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            unique_ptr_220d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test,
                >::internal_new_6bf65());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestJumpWithConstantsAndWideConstants(this as *mut RunBytecodeGraphBuilderTest, 1);
    }
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f827);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpWithConstantsAndWideConstants_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            unique_ptr_f827::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test,
                >::internal_new_9bf5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestJumpWithConstantsAndWideConstants(this as *mut RunBytecodeGraphBuilderTest, 2);
    }
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5e37_55e37);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpWithConstantsAndWideConstants_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            __Cr_unique_ptr_5e37_55e37::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test,
                >::internal_new_5f756());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunBytecodeGraphBuilderTest::TestJumpWithConstantsAndWideConstants(this as *mut RunBytecodeGraphBuilderTest, 3);
    }
}

pub static RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad4a);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpWithConstantsAndWideConstants_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2578,
            ),
            unique_ptr_ad4a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test,
                >::internal_new_b21bc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_JumpWithConstantsAndWideConstants_3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut snippets: [ExpectedSnippet_0; 4] = [
            ExpectedSnippet_0 {
                code_snippet: c"with({x:42}) return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(42),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"with({}) { var y = 10; return y;}".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var y = {x:42}; function inner() {   var x = 20;   with(y) return x;}return inner();"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(42),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var y = {x:42}; function inner(o) {   var x = 20;   with(o) return x;}return inner(y);"
                    .as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(42),
                    isolate,
                ))],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b84f);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderWithStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2580,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2580,
            ),
            unique_ptr_b84f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test,
                >::internal_new_94231());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderWithStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        // const declarations are block scoped.
        let mut snippets: [ExpectedSnippet_0; 12] = [
            ExpectedSnippet_0 {
                code_snippet: c"const x = 3; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(3), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x = 10; x = x + 20; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(30),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x = 10; x = 20; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(20),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x; x = 20; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(20),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; { let x = 30; } return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x = 10; { let x = 20; } return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; eval('let x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; eval('const x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; { const x = 20; } return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var x = 10; { const x = 20; return x;} return -1;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(20),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet:
                    c"var a = 10;\nfor (var i = 0; i < 10; ++i) {\n const x = i;\n a = a + x;\n}\nreturn a;\n".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(55),
                    isolate,
                ))],
            },
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() {'use strict'; %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e012);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderConstDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2615,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2615,
            ),
            unique_ptr_e012::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test,
                >::internal_new_d2697());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclaration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut snippets: [ExpectedSnippet_0; 4] = [
            ExpectedSnippet_0 {
                code_snippet: c"const x = 3; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(3), isolate))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x = 10; x = x + 20; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(30),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x; x = 20; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(20),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"let x; function f1() {return x;}; return x;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(factory as *mut FactoryBase<Factory>),
                )],
            },
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < rt::len(&raw const snippets) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() {'use strict'; %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut snippets as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *snippets[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0680);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderConstDeclarationLookupSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2673,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2673,
            ),
            unique_ptr_0680::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test,
                >::internal_new_d6e3d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstDeclarationLookupSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let prologue: *const i8 = c"function OuterMost() {\n  const outerConst = 10;\n  let outerLet = 20;\n  function Outer() {\n    function Inner() {\n      this.innerFunc = function() { ".as_ptr();
        let epilogue: *const i8 = c"      }\n    }\n    this.getInnerFunc =         function() {return new Inner().innerFunc;}\n  }\n  this.getOuterFunc =     function() {return new Outer().getInnerFunc();}}\nvar f = new OuterMost().getOuterFunc();\nf();\n".as_ptr();
        // Tests for let / constant.
        let mut const_decl: [ExpectedSnippet_0; 6] = [
            ExpectedSnippet_0 {
                code_snippet: c"return outerConst;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(10),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"return outerLet;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(20),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"outerLet = 30; return outerLet;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(30),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var outerLet = 40; return outerLet;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(40),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"var outerConst = 50; return outerConst;".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(50),
                    isolate,
                ))],
            },
            ExpectedSnippet_0 {
                code_snippet: c"try { outerConst = 30 } catch(e) { return -1; }".as_ptr(),
                return_value_and_parameters: [Handle::<Object>::new_T_172::<Smi>(handle_Smi(
                    Smi::FromInt(-1),
                    isolate,
                ))],
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const const_decl) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"%s %s %s".as_ptr(),
                    rt::va!(prologue, (*(&raw mut const_decl as *mut ExpectedSnippet_0).add(i)).code_snippet, epilogue),
                );
                let mut tester =
                    BytecodeGraphTester::new(isolate, __Cr_array_b7f31::<i8, 1024>::data(script), c"*".as_ptr());
                let mut callable = rt::room!(BytecodeGraphCallable);
                BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
                let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
                    BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
                );
                rt::check!(
                    Object::SameValue(
                        return_value.internal_op_deref_const_1a7e3(),
                        (*(&raw mut const_decl as *mut ExpectedSnippet_0).add(i))
                            .compiler_return_value_const_1e261()
                            .internal_op_deref_const_2e33d()
                    ),
                    V8_Fatal,
                    c"Object::SameValue(*return_value, *const_decl[i].return_value())"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3e8);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderConstInLookupContextChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2714,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2714,
            ),
            unique_ptr_a3e8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test,
                >::internal_new_a14be());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderConstInLookupContextChain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut illegal_const_decl: [ExpectedSnippet_0_const_i8_ptr; 6] = [
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"const x = x = 10 + 3; return x;".as_ptr(),
                return_value_and_parameters: [
                    c"Uncaught ReferenceError: Cannot access 'x' before initialization".as_ptr()
                ],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"const x = 10; x = 20; return x;".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"const x = 10; { x = 20; } return x;".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"const x = 10; eval('x = 20;'); return x;".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"let x = x + 10; return x;".as_ptr(),
                return_value_and_parameters: [
                    c"Uncaught ReferenceError: Cannot access 'x' before initialization".as_ptr()
                ],
            },
            ExpectedSnippet_0_const_i8_ptr {
                code_snippet: c"'use strict'; (function f1() { f1 = 123; })() ".as_ptr(),
                return_value_and_parameters: [c"Uncaught TypeError: Assignment to constant variable.".as_ptr()],
            },
        ];
        // Tests for sloppy mode.
        let mut i: usize = 0;
        while i < rt::len(&raw const illegal_const_decl) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() { %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut illegal_const_decl as *mut ExpectedSnippet_0_const_i8_ptr).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let message = Message::Get(Local::<Message>::op_arrow(&BytecodeGraphTester::CheckThrowsReturnMessage(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    (*(&raw mut illegal_const_decl as *mut ExpectedSnippet_0_const_i8_ptr).add(i))
                        .compiler_return_value_const_1e261(),
                );
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<String_>::op_arrow(&raw const message) as *const Value,
                        crate::include::v8_isolate::Isolate::GetCurrentContext(
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform
                            )
                        ),
                        Local::<Value>::new_T_373::<String_>(expected_string)
                    )),
                    V8_Fatal,
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i = i.wrapping_add(1);
        }
        // Tests for strict mode.
        let mut i: usize = 0;
        while i < rt::len(&raw const illegal_const_decl) {
            {
                rt::local!(script, __Cr_array_b7f31<i8, 1024>);
                SNPrintF(
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(script),
                    c"function %s() {'use strict'; %s }\n%s();".as_ptr(),
                    rt::va!(
                        kFunctionName.p() as *const i8,
                        (*(&raw mut illegal_const_decl as *mut ExpectedSnippet_0_const_i8_ptr).add(i)).code_snippet,
                        kFunctionName.p() as *const i8
                    ),
                );
                let mut tester = BytecodeGraphTester::new(
                    isolate,
                    __Cr_array_b7f31::<i8, 1024>::data(script),
                    kFunctionName.p() as *const i8,
                );
                let message = Message::Get(Local::<Message>::op_arrow(&BytecodeGraphTester::CheckThrowsReturnMessage(
                    &raw mut tester,
                )));
                let expected_string = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    (*(&raw mut illegal_const_decl as *mut ExpectedSnippet_0_const_i8_ptr).add(i))
                        .compiler_return_value_const_1e261(),
                );
                rt::check!(
                    Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                        Local::<String_>::op_arrow(&raw const message) as *const Value,
                        crate::include::v8_isolate::Isolate::GetCurrentContext(
                            WithIsolateMixin_TestWithPlatform::v8_isolate(
                                this as *const WithIsolateMixin_TestWithPlatform
                            )
                        ),
                        Local::<Value>::new_T_373::<String_>(expected_string)
                    )),
                    V8_Fatal,
                    c"message->Equals(v8_isolate()->GetCurrentContext(), expected_string) .FromJust()"
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b846);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderIllegalConstDeclaration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2761,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2761,
            ),
            unique_ptr_b846::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test,
                >::internal_new_f1628());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderIllegalConstDeclaration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountBreakDebugDelegate {
    pub base: DebugDelegate,
    pub debug_break_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountBreakDebugDelegate_vtable {
    pub destroy: unsafe fn(*mut CountBreakDebugDelegate),
    pub delete: unsafe fn(*mut CountBreakDebugDelegate),
    pub ScriptCompiled: unsafe fn(*mut CountBreakDebugDelegate, usize, bool),
    pub BreakProgramRequested: unsafe fn(*mut CountBreakDebugDelegate, usize, *const vector_i32, u32),
    pub BreakOnInstrumentation:
        unsafe fn(*mut CountBreakDebugDelegate, usize, i32) -> DebugDelegate_ActionAfterInstrumentation,
    pub ExceptionThrown: unsafe fn(*mut CountBreakDebugDelegate, usize, usize, usize, bool, ExceptionType),
    pub IsFunctionBlackboxed: unsafe fn(*mut CountBreakDebugDelegate, usize, *const Location, *const Location) -> bool,
    pub ShouldBeSkipped: unsafe fn(*mut CountBreakDebugDelegate, usize, i32, i32) -> bool,
    pub ShouldEnterFunction: unsafe fn(*mut CountBreakDebugDelegate, usize, *const Location, *const Location) -> bool,
    pub BreakpointConditionEvaluated: unsafe fn(*mut CountBreakDebugDelegate, usize, i32, bool, usize),
}

pub static CountBreakDebugDelegate_VTABLE: rt::Const<(rt::VTable<CountBreakDebugDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CountBreakDebugDelegate_vtable {
            destroy: CountBreakDebugDelegate::dtor,
            delete: |p0| unsafe {
                CountBreakDebugDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ScriptCompiled: |p0, p1, p2| unsafe {
                DebugDelegate::ScriptCompiled(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            BreakProgramRequested: |p0, p1, p2, p3| unsafe {
                CountBreakDebugDelegate::BreakProgramRequested(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            BreakOnInstrumentation: |p0, p1, p2| unsafe {
                DebugDelegate::BreakOnInstrumentation(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2)
            },
            ExceptionThrown: |p0, p1, p2, p3, p4, p5| unsafe {
                DebugDelegate::ExceptionThrown(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                )
            },
            IsFunctionBlackboxed: |p0, p1, p2, p3| unsafe {
                DebugDelegate::IsFunctionBlackboxed(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            ShouldBeSkipped: |p0, p1, p2, p3| unsafe {
                DebugDelegate::ShouldBeSkipped(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            ShouldEnterFunction: |p0, p1, p2, p3| unsafe {
                DebugDelegate::ShouldEnterFunction(p0 as *mut DebugDelegate, rt::same_bytes(p1), p2, p3)
            },
            BreakpointConditionEvaluated: |p0, p1, p2, p3, p4| unsafe {
                DebugDelegate::BreakpointConditionEvaluated(
                    p0 as *mut DebugDelegate,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                    rt::same_bytes(p4),
                )
            },
        },
    },));

impl CountBreakDebugDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DebugDelegate::new(), debug_break_count: 0 };
        this.base.vptr = &raw const CountBreakDebugDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DebugDelegate::dtor(this as *mut DebugDelegate); }

    #[inline]
    pub unsafe fn BreakProgramRequested(
        this: *mut Self,
        paused_context: Local<Context>,
        p2: *const vector_i32,
        break_reasons: EnumSet<u8, i32>,
    ) {
        (*this).debug_break_count = (*this).debug_break_count.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test {
    pub base: RunBytecodeGraphBuilderTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_vtable {
    pub destroy: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test),
    pub delete: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test),
    pub SetUp: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test),
    pub TearDown: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test),
    pub TestBody: unsafe fn(*mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test),
    pub Setup: unsafe fn(
        *mut RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_VTABLE: rt::Const<(
    rt::VTable<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_vtable {
        destroy: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test::dtor,
        delete: |p0| unsafe {
            RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RunBytecodeGraphBuilderTest::ctor(this as *mut RunBytecodeGraphBuilderTest);
        *(this as *mut *const rt::Table) =
            &raw const RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut delegate = CountBreakDebugDelegate::new();
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        SetDebugDelegate(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw mut delegate as *mut DebugDelegate,
        );
        let snippet = ExpectedSnippet_0 {
            code_snippet: c"function f() {  debugger;}f();".as_ptr(),
            return_value_and_parameters: [Handle::<Object>::new_T_172::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )],
        };
        let mut tester = BytecodeGraphTester::new(isolate, snippet.code_snippet, kFunctionName.p() as *const i8);
        let mut callable = rt::room!(BytecodeGraphCallable);
        BytecodeGraphTester::GetCallable(&raw mut callable, &raw mut tester, kFunctionName.p() as *const i8);
        let return_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
            BytecodeGraphCallable::call(&raw mut callable).ToHandleChecked(),
        );
        SetDebugDelegate(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<DebugDelegate>(),
        );
        rt::check!(
            return_value.is_identical_to::<Object>(snippet.compiler_return_value_const_1e261()),
            V8_Fatal,
            c"return_value.is_identical_to(snippet.return_value())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, delegate.debug_break_count);
        rt::check!(_cmp, V8_Fatal, c"2 == delegate.debug_break_count");
    }
}

pub static RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_test_info_() {
    *RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7b45);
        string::ctor_0(t_1.p(), c"RunBytecodeGraphBuilderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeGraphBuilderDebuggerStatement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_RunBytecodeGraphBuilderTest(),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2819,
            ),
            SuiteApiResolver::<RunBytecodeGraphBuilderTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/run-bytecode-graph-builder-unittest.cc".as_ptr(),
                2819,
            ),
            unique_ptr_7b45::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test>,
                >(TestFactoryImpl::<
                    RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test,
                >::internal_new_759f8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunBytecodeGraphBuilderTest_BytecodeGraphBuilderDebuggerStatement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RunBytecodeGraphBuilderTest::dtor(this as *mut RunBytecodeGraphBuilderTest); }
}
