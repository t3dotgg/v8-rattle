// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-internal.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_maybe::Nothing_ShouldThrow;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::{CmpGTImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::{ArrayVector_i8_2200, VectorOf_DirectHandle_Object_DirectHandle_Object_ptr};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_array::GenericArrayPushVararg;
use crate::src::builtins::superspread::SuperSpreadArgs;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, ExternalArrayType, allocation_type, kDontThrow, kTaggedAligned, kTaggedSize,
};
use crate::src::common::message_template::{MessageTemplateFromInt, message_template};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::copies::base::macros::IsAligned_i32_i32;
use crate::src::copies::lib::__optional::optional::optional_BytecodeOffset;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext, StackLimitCheck};
use crate::src::execution::messages::{ErrorUtils, MessageHandler, MessageLocation};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_Symbol, DirectHandle_TemplateObjectDescription,
    HandleScope, Handle_FixedArray, Handle_JSFunction, Handle_Object, Handle_String_, Is_JSReceiver_JSAny, handle_Smi,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::DoubleToRadixStringView;
use crate::src::objects::casting::{
    Cast_ContextCell_HeapObject_Handle, Cast_JSReceiver_JSAny_Handle, TryCast_FixedArray_Object_Handle,
    TryCast_JSFunction_JSAny_Handle, TryCast_JSReceiver_JSAny_DirectHandle,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindToString, code_kind};
use crate::src::objects::contexts::Context;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{GetShouldThrow, Object, UPDATE_WRITE_BARRIER, element_types};
use crate::src::objects::oddball_predicates::{IsNull, IsTheHole, IsUndefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Context, Tagged_HeapObject, Tagged_JSObject, Tagged_Object};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::BytecodeOffset;

pub unsafe fn Runtime_AccessCheck(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AccessCheck(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AccessCheck(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    if !Isolate::MayAccess(
        isolate,
        DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
        object,
    ) {
        let isolate__ = isolate;
        if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_FatalProcessOutOfMemoryInAllocateRaw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FatalProcessOutOfMemoryInAllocateRaw(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FatalProcessOutOfMemoryInAllocateRaw(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Heap::FatalProcessOutOfMemory(Isolate::heap(isolate), c"CodeStubAssembler::AllocateRaw".as_ptr())
}

pub unsafe fn Runtime_FatalProcessOutOfMemoryInvalidArrayLength(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FatalProcessOutOfMemoryInvalidArrayLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FatalProcessOutOfMemoryInvalidArrayLength(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Heap::FatalProcessOutOfMemory(Isolate::heap(isolate), c"invalid array length".as_ptr())
}

pub unsafe fn Runtime_FatalInvalidSize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FatalInvalidSize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FatalInvalidSize(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::fatal!(V8_Fatal, c"Invalid size")
}

pub unsafe fn Runtime_Throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Throw(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Throw(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::Throw(
        isolate,
        RuntimeArguments::op_index(&raw const args, 0),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ReThrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ReThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReThrow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::ReThrow(isolate, RuntimeArguments::op_index(&raw const args, 0))
}

pub unsafe fn Runtime_ReThrowWithMessage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ReThrowWithMessage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReThrowWithMessage(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::ReThrow_Tagged_Object(
        isolate,
        RuntimeArguments::op_index(&raw const args, 0),
        RuntimeArguments::op_index(&raw const args, 1),
    )
}

pub unsafe fn Runtime_ThrowStackOverflow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowStackOverflow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowStackOverflow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::StackOverflow(isolate)
}

pub unsafe fn Runtime_VarargStackOverflow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_VarargStackOverflow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_VarargStackOverflow(
    mut args: RuntimeArguments,
    mut isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
        return Isolate::StackOverflow(isolate);
    }
    let mut nargs: i32 = args.length();
    if nargs >= SuperSpreadArgs::kNumExtraArgs {
        let maybe_receiver =
            RuntimeArguments::at_JSAny(&raw const args, nargs.wrapping_sub(SuperSpreadArgs::kReceiverOffsetFromEnd));
        let maybe_target =
            RuntimeArguments::at_JSAny(&raw const args, nargs.wrapping_sub(SuperSpreadArgs::kTargetOffsetFromEnd));
        let maybe_arglist =
            RuntimeArguments::at_Object(&raw const args, nargs.wrapping_sub(SuperSpreadArgs::kArglistOffsetFromEnd));
        let mut args_length = RuntimeArguments::smi_value_at(
            &raw const args,
            nargs.wrapping_sub(SuperSpreadArgs::kArglistLengthOffsetFromEnd),
        );
        if (*v8_flags.p()).superspreading.to_bool() {
            let mut target = Handle_JSFunction::new();
            let mut arglist = Handle_FixedArray::new();
            if TryCast_JSFunction_JSAny_Handle(maybe_target, &raw mut target)
                && Is_JSReceiver_JSAny(maybe_receiver)
                && TryCast_FixedArray_Object_Handle(maybe_arglist, &raw mut arglist)
            {
                let receiver = Cast_JSReceiver_JSAny_Handle(maybe_receiver, SourceLocation::CurrentIfDebug());
                let GetMergedArglist = __RT_impl_Runtime_VarargStackOverflow_Lambda {
                    nargs: &raw mut nargs,
                    args_length: &raw mut args_length,
                    isolate: &raw mut isolate,
                    arglist: &raw mut arglist,
                    args: &raw mut args,
                };
                if Code::builtin_id(
                    JSFunction::code(target.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate)).op_arrow(),
                ) == builtin::ArrayPrototypePush
                {
                    return GenericArrayPushVararg(
                        isolate,
                        DirectHandle_JSReceiver::new_JSReceiver(receiver),
                        DirectHandle_FixedArray::new_FixedArray(__RT_impl_Runtime_VarargStackOverflow_Lambda::call(
                            &raw const GetMergedArglist,
                        )),
                    );
                }
            }
        }
    }
    Isolate::StackOverflow(isolate)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __RT_impl_Runtime_VarargStackOverflow_Lambda {
    pub nargs: *mut i32,
    pub args_length: *mut i32,
    pub isolate: *mut *mut Isolate,
    pub arglist: *mut Handle_FixedArray,
    pub args: *mut RuntimeArguments,
}

impl __RT_impl_Runtime_VarargStackOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle_FixedArray {
        let stack_arg_count: i32 = (*(*this).nargs).wrapping_sub(SuperSpreadArgs::kNumExtraArgs);
        let total_args: i32 = stack_arg_count.wrapping_add(*(*this).args_length);
        if stack_arg_count == 0 {
            return Factory::CopyFixedArrayUpTo(
                Isolate::factory(*(*this).isolate),
                DirectHandle_FixedArray::new_FixedArray(*(*this).arglist),
                *(*this).args_length as u32,
                allocation_type::kYoung,
            );
        }
        let merged = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(*(*this).isolate) as *mut FactoryBase_Factory,
            total_args as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for i in 0..stack_arg_count {
            TaggedArrayBase_FixedArray_Object::set(
                merged.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                RuntimeArguments::at_Object((*this).args, stack_arg_count.wrapping_sub(i).wrapping_sub(1)).op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        FixedArray::CopyElements(
            merged.op_arrow().op_arrow(),
            *(*this).isolate,
            stack_arg_count as u32,
            (*(*this).arglist).op_deref(),
            0,
            *(*this).args_length as u32,
            UPDATE_WRITE_BARRIER,
        );
        merged
    }
}

pub unsafe fn Runtime_ThrowSymbolAsyncIteratorInvalid(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSymbolAsyncIteratorInvalid(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSymbolAsyncIteratorInvalid(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kSymbolAsyncIteratorInvalid)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_TerminateExecution(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TerminateExecution(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TerminateExecution(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::TerminateExecution(isolate)
}

pub unsafe fn NewError(isolate: *mut Isolate, args: RuntimeArguments, constructor_fn: rt::MemberFn) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = RuntimeArguments::smi_value_at(&raw const args, 0);
    let kMaxMessageArgs: i32 = 3;
    let mut message_args: [DirectHandle_Object; 3] = {
        let mut v_1 = rt::room!([DirectHandle_Object; 3]);
        rt::construct_array(&raw mut v_1 as *mut DirectHandle_Object, 3usize, |e_2| *e_2 = DirectHandle_Object::new());
        v_1
    };
    let mut num_message_args: i32 = 0;
    while num_message_args < kMaxMessageArgs
        && args.length() > num_message_args.wrapping_add(1)
        && !IsTheHole(RuntimeArguments::op_index(&raw const args, num_message_args.wrapping_add(1)))
    {
        *(&raw mut message_args as *mut DirectHandle_Object).offset(num_message_args as isize) =
            DirectHandle_Object::new_Object(RuntimeArguments::at_Object(
                &raw const args,
                num_message_args.wrapping_add(1),
            ));
        num_message_args = num_message_args.wrapping_add(1);
    }
    let message_id = MessageTemplateFromInt(message_id_smi);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(constructor_fn
                .get::<unsafe fn(*mut Isolate) -> Handle_JSFunction, _>(isolate)(
                constructor_fn.adjust(isolate)
            )),
            message_id,
            VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
                &raw mut message_args as *mut DirectHandle_Object,
                num_message_args as usize,
            )
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn ThrowError(isolate: *mut Isolate, args: RuntimeArguments, constructor_fn: rt::MemberFn) -> Tagged_Object {
    Isolate::Throw(isolate, NewError(isolate, args, constructor_fn), std::ptr::null_mut::<MessageLocation>(), false)
}

pub unsafe fn Runtime_ThrowRangeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowRangeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowRangeError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
        let message_id_smi = RuntimeArguments::smi_value_at(&raw const args, 0);
        // If the result of a BigInt computation is truncated to 64 bit, Turbofan
        // can sometimes truncate intermediate results already, which can prevent
        // those from exceeding the maximum length, effectively preventing a
        // RangeError from being thrown. As this is a performance optimization, this
        // behavior is accepted. To prevent the correctness fuzzer from detecting
        // this difference, we crash the program.
        if MessageTemplateFromInt(message_id_smi) == message_template::kBigIntTooBig {
            FatalNoSecurityImpact(c"Aborting on invalid BigInt length".as_ptr(), rt::va!());
        }
    }
    ThrowError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::range_error_function as unsafe fn(*mut Isolate) -> Handle_JSFunction),
    )
}

pub unsafe fn Runtime_ThrowTypeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowTypeError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    ThrowError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle_JSFunction),
    )
}

pub unsafe fn Runtime_ThrowTypeErrorIfStrict(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowTypeErrorIfStrict(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowTypeErrorIfStrict(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    if GetShouldThrow(isolate, Nothing_ShouldThrow()) as i32 == kDontThrow as i32 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    ThrowError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle_JSFunction),
    )
}

pub unsafe fn ElementsKindToType(fixed_elements_kind: ElementsKind) -> *const i8 {
    match fixed_elements_kind {
        UINT8_ELEMENTS => c"Uint8Array".as_ptr(),
        INT8_ELEMENTS => c"Int8Array".as_ptr(),
        UINT16_ELEMENTS => c"Uint16Array".as_ptr(),
        INT16_ELEMENTS => c"Int16Array".as_ptr(),
        UINT32_ELEMENTS => c"Uint32Array".as_ptr(),
        INT32_ELEMENTS => c"Int32Array".as_ptr(),
        BIGUINT64_ELEMENTS => c"BigUint64Array".as_ptr(),
        BIGINT64_ELEMENTS => c"BigInt64Array".as_ptr(),
        UINT8_CLAMPED_ELEMENTS => c"Uint8ClampedArray".as_ptr(),
        FLOAT32_ELEMENTS => c"Float32Array".as_ptr(),
        FLOAT64_ELEMENTS => c"Float64Array".as_ptr(),
        FLOAT16_ELEMENTS => c"Float16Array".as_ptr(),
        RAB_GSAB_UINT8_ELEMENTS => c"Uint8Array".as_ptr(),
        RAB_GSAB_INT8_ELEMENTS => c"Int8Array".as_ptr(),
        RAB_GSAB_UINT16_ELEMENTS => c"Uint16Array".as_ptr(),
        RAB_GSAB_INT16_ELEMENTS => c"Int16Array".as_ptr(),
        RAB_GSAB_UINT32_ELEMENTS => c"Uint32Array".as_ptr(),
        RAB_GSAB_INT32_ELEMENTS => c"Int32Array".as_ptr(),
        RAB_GSAB_BIGUINT64_ELEMENTS => c"BigUint64Array".as_ptr(),
        RAB_GSAB_BIGINT64_ELEMENTS => c"BigInt64Array".as_ptr(),
        RAB_GSAB_UINT8_CLAMPED_ELEMENTS => c"Uint8ClampedArray".as_ptr(),
        RAB_GSAB_FLOAT32_ELEMENTS => c"Float32Array".as_ptr(),
        RAB_GSAB_FLOAT64_ELEMENTS => c"Float64Array".as_ptr(),
        RAB_GSAB_FLOAT16_ELEMENTS => c"Float16Array".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn Runtime_ThrowInvalidTypedArrayAlignment(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowInvalidTypedArrayAlignment(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowInvalidTypedArrayAlignment(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let map = DirectHandle_Map::new_Map(RuntimeArguments::at_Map(&raw const args, 0));
    let problem_string = RuntimeArguments::at_String_(&raw const args, 1);
    let kind = Map::elements_kind(map.op_arrow().op_arrow().op_arrow());
    let type_ = FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ElementsKindToType(kind),
        allocation_type::kYoung,
    );
    let mut external_type: ExternalArrayType = 0;
    let mut size: usize = 0;
    Factory::TypeAndSizeForElementsKind(kind, &raw mut external_type, &raw mut size);
    let element_size = Handle_Object::new_Smi(handle_Smi(Smi::FromInt(size as i32), isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_Handle_String__b82b(
                Isolate::factory(isolate__),
                message_template::kInvalidTypedArrayAlignment,
                problem_string,
                type_,
                element_size,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_UnwindAndFindExceptionHandler(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_UnwindAndFindExceptionHandler(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_UnwindAndFindExceptionHandler(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::UnwindAndFindHandler(isolate)
}

pub unsafe fn Runtime_PropagateException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PropagateException(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PropagateException(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
}

pub unsafe fn Runtime_ThrowReferenceError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowReferenceError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowReferenceError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_Object(&raw const args, 0);
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError_Handle_Object(Isolate::factory(isolate__), message_template::kNotDefined, name)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowAccessedUninitializedVariable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowAccessedUninitializedVariable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowAccessedUninitializedVariable(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_Object(&raw const args, 0);
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError_Handle_Object(
                Isolate::factory(isolate__),
                message_template::kAccessedUninitializedVariable,
                name,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_NewError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let template_index = RuntimeArguments::smi_value_at(&raw const args, 0);
    let arg0 = RuntimeArguments::at_Object(&raw const args, 1);
    let message_template = MessageTemplateFromInt(template_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewError_Handle_Object(Isolate::factory(isolate), message_template, arg0).op_deref().base.base,
    )
}

pub unsafe fn Runtime_NewTypeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewTypeError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    NewError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle_JSFunction),
    )
}

pub unsafe fn Runtime_NewReferenceError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewReferenceError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewReferenceError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let template_index = RuntimeArguments::smi_value_at(&raw const args, 0);
    let message_template = MessageTemplateFromInt(template_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewReferenceError(Isolate::factory(isolate), message_template).op_deref().base.base,
    )
}

pub unsafe fn Runtime_ThrowInvalidStringLength(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowInvalidStringLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowInvalidStringLength(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowIteratorResultNotAnObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowIteratorResultNotAnObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowIteratorResultNotAnObject(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = RuntimeArguments::at_Object(&raw const args, 0);
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_Object(
                Isolate::factory(isolate__),
                message_template::kIteratorResultNotAnObject,
                value,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowThrowMethodMissing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowThrowMethodMissing(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowThrowMethodMissing(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kThrowMethodMissing)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowSymbolIteratorInvalid(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSymbolIteratorInvalid(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSymbolIteratorInvalid(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kSymbolIteratorInvalid)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowNoAccess(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowNoAccess(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowNoAccess(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(verwaest): We would like to throw using the calling context instead
    // of the entered context but we don't currently have access to that.
    let impl_ = Isolate::handle_scope_implementer(isolate);
    let mut save = rt::room!(SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(
        &raw mut save,
        isolate,
        Tagged_Context::new_NativeContext(Context::native_context(
            HandleScopeImplementer::LastEnteredContext(impl_).op_arrow().op_arrow().op_arrow() as *const Context,
        )),
    );
    let _save = rt::guard(&raw mut save);
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kNoAccess).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowNotConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowNotConstructor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowNotConstructor(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = RuntimeArguments::at_Object(&raw const args, 0);
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_Object(Isolate::factory(isolate__), message_template::kNotConstructor, object)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowTargetNonFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowTargetNonFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowTargetNonFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = RuntimeArguments::at_Object(&raw const args, 0);
    let target = RuntimeArguments::at_String_(&raw const args, 1);
    let type_ = Object::TypeOf(isolate, DirectHandle_Object::new_Object(object));
    let mut msg = Handle_String_::new();
    if IsNull(object.op_deref()) {
        // "which is null"
        msg = Handle_String_::new_InternalizedString(FactoryBase_Factory::null_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    } else if IsUndefined(object.op_deref()) {
        // "which is undefined"
        msg = Handle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
    } else if String_::Equals(
        FactoryBase_Factory::object_string(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_arrow().op_arrow()
            as *const String_,
        type_.op_deref(),
    ) {
        // "which is an object"
        msg = FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"an object".as_ptr(),
            allocation_type::kYoung,
        );
    } else {
        // "which is a typeof arg"
        msg = FactoryBase_Factory::NewConsString_Handle(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            FactoryBase_Factory::NewStringFromAsciiChecked(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                c"a ".as_ptr(),
                allocation_type::kYoung,
            ),
            type_,
            allocation_type::kYoung,
        )
        .ToHandleChecked();
    }
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__ae2f(
                Isolate::factory(isolate__),
                message_template::kTargetNonFunction,
                target,
                object,
                msg,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_StackGuard(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StackGuard(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StackGuard(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
        return Isolate::StackOverflow(isolate);
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect)
}

pub unsafe fn Runtime_HandleNoHeapWritesInterrupts(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HandleNoHeapWritesInterrupts(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HandleNoHeapWritesInterrupts(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
        return Isolate::StackOverflow(isolate);
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kNoHeapWrites)
}

pub unsafe fn Runtime_StackGuardWithGap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StackGuardWithGap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StackGuardWithGap(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let gap = RuntimeArguments::positive_smi_value_at(&raw const args, 0);
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, gap as usize) {
        return Isolate::StackOverflow(isolate);
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect)
}

pub unsafe fn BytecodeBudgetInterruptWithStackCheck(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    code_kind: CodeKind,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(args, 0));
    // Check for stack interrupts here so that we can fold the interrupt check
    // into bytecode budget interrupts.
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
        // We ideally wouldn't actually get StackOverflows here, since we stack
        // check on bytecode entry, but it's possible that this check fires due to
        // the runtime function call being what overflows the stack.
        return Isolate::StackOverflow(isolate);
    } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
        let return_value =
            StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
        if !IsUndefined(return_value) {
            return return_value;
        }
    }
    TieringManager::OnInterruptTick(Isolate::tiering_manager(isolate), function, code_kind);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn BytecodeBudgetInterrupt(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    code_kind: CodeKind,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(args, 0));
    JSFunction::TraceOptimizationStatus(
        function.op_arrow().op_arrow().op_arrow(),
        c"budget from %s".as_ptr(),
        rt::va!(CodeKindToString(code_kind)),
    );
    TieringManager::OnInterruptTick(Isolate::tiering_manager(isolate), function, code_kind);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterruptWithStackCheck(isolate, &raw mut args, code_kind::INTERPRETED_FUNCTION)
}

pub unsafe fn Runtime_BytecodeBudgetInterrupt_Ignition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterrupt_Ignition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterrupt_Ignition(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::INTERPRETED_FUNCTION)
}

pub unsafe fn Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterruptWithStackCheck(isolate, &raw mut args, code_kind::BASELINE)
}

pub unsafe fn Runtime_BytecodeBudgetInterrupt_Sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterrupt_Sparkplug(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterrupt_Sparkplug(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::BASELINE)
}

pub unsafe fn Runtime_BytecodeBudgetInterrupt_Maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterrupt_Maglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterrupt_Maglev(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::MAGLEV)
}

pub unsafe fn Runtime_BytecodeBudgetLoopInterrupt_Maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetLoopInterrupt_Maglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetLoopInterrupt_Maglev(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let osr_offset = BytecodeOffset::new(RuntimeArguments::smi_value_at(&raw const args, 1));
    // Check for stack interrupts here so that we can fold the interrupt check
    // into bytecode budget interrupts.
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
        return Isolate::StackOverflow(isolate);
    } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kNoHeapWrites) {
        let return_value =
            StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kNoHeapWrites);
        if !IsUndefined(return_value) {
            return return_value;
        }
    }
    if !osr_offset.IsNone()
        && Isolate::concurrent_recompilation_enabled(isolate)
        && StackGuard::CheckInstallCode(Isolate::stack_guard(isolate))
    {
        OptimizingCompileDispatcher::InstallOptimizedFunctionsIfReady(
            Isolate::optimizing_compile_dispatcher(isolate),
            function,
            optional_BytecodeOffset::new_BytecodeOffset_ref_0(osr_offset),
        );
    }
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::MAGLEV)
}

pub unsafe fn Runtime_AllocateInYoungGeneration(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllocateInYoungGeneration(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateInYoungGeneration(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = RuntimeArguments::smi_value_at(&raw const args, 0);
    let flags = RuntimeArguments::smi_value_at(&raw const args, 1);
    let mut alignment = flags as AllocationAlignment;
    rt::check!(IsAligned_i32_i32(size, kTaggedSize), V8_Fatal, c"IsAligned(size, kTaggedSize)");
    let _cmp = CmpGTImpl_i32_i32(size, 0);
    rt::check!(_cmp, V8_Fatal, c"size > 0");
    // TODO(v8:9472): Until double-aligned allocation is fixed for new-space
    // allocations, don't request it.
    alignment = kTaggedAligned;
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewFillerObject(
            Isolate::factory(isolate),
            size,
            alignment,
            allocation_type::kYoung,
            allocation_origin::kGeneratedCode,
        )
        .op_deref()
        .base,
    )
}

pub unsafe fn Runtime_AllocateInOldGeneration(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllocateInOldGeneration(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateInOldGeneration(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = RuntimeArguments::smi_value_at(&raw const args, 0);
    let flags = RuntimeArguments::smi_value_at(&raw const args, 1);
    let alignment = flags as AllocationAlignment;
    rt::check!(IsAligned_i32_i32(size, kTaggedSize), V8_Fatal, c"IsAligned(size, kTaggedSize)");
    let _cmp = CmpGTImpl_i32_i32(size, 0);
    rt::check!(_cmp, V8_Fatal, c"size > 0");
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewFillerObject(
            Isolate::factory(isolate),
            size,
            alignment,
            allocation_type::kOld,
            allocation_origin::kGeneratedCode,
        )
        .op_deref()
        .base,
    )
}

pub unsafe fn Runtime_AllocateInSharedHeap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllocateInSharedHeap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateInSharedHeap(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = RuntimeArguments::smi_value_at(&raw const args, 0);
    let flags = RuntimeArguments::smi_value_at(&raw const args, 1);
    let alignment = flags as AllocationAlignment;
    rt::check!(IsAligned_i32_i32(size, kTaggedSize), V8_Fatal, c"IsAligned(size, kTaggedSize)");
    let _cmp = CmpGTImpl_i32_i32(size, 0);
    rt::check!(_cmp, V8_Fatal, c"size > 0");
    let result: Tagged_HeapObject = Factory::NewFillerObject(
        Isolate::factory(isolate),
        size,
        alignment,
        allocation_type::kSharedOld,
        allocation_origin::kGeneratedCode,
    )
    .op_deref();
    Tagged_Object::new_TaggedImpl_1_usize(result.base)
}

pub unsafe fn Runtime_AllocateByteArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllocateByteArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateByteArray(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let length = RuntimeArguments::positive_smi_value_at(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewByteArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            length,
            allocation_type::kYoung,
            kTaggedAligned,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ThrowIteratorError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowIteratorError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowIteratorError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(ErrorUtils::NewIteratorError(isolate, object).op_deref().base.base),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowSpreadArgError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSpreadArgError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSpreadArgError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = RuntimeArguments::smi_value_at(&raw const args, 0);
    let message_id = MessageTemplateFromInt(message_id_smi);
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    ErrorUtils::ThrowSpreadArgError(isolate, message_id, object)
}

pub unsafe fn Runtime_ThrowCalledNonCallable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowCalledNonCallable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowCalledNonCallable(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            ErrorUtils::NewCalledNonCallableError(isolate, object).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowConstructedNonConstructable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstructedNonConstructable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstructedNonConstructable(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            ErrorUtils::NewConstructedNonConstructable(isolate, object).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowPatternAssignmentNonCoercible(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowPatternAssignmentNonCoercible(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowPatternAssignmentNonCoercible(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    ErrorUtils::ThrowLoadFromNullOrUndefined(isolate, object, MaybeDirectHandle_Object::new())
}

pub unsafe fn Runtime_ThrowConstructorReturnedNonObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstructorReturnedNonObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstructorReturnedNonObject(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kDerivedConstructorReturnedNonObject)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_CreateListFromArrayLike(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateListFromArrayLike(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateListFromArrayLike(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let mut result__ = DirectHandle_FixedArray::new();
    let isolate__ = isolate;
    if !Object::CreateListFromArrayLike(isolate, object, element_types::kAll).To_FixedArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_IncrementUseCounter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IncrementUseCounter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IncrementUseCounter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let counter = RuntimeArguments::smi_value_at(&raw const args, 0);
    Isolate::CountUsage(isolate, counter as Isolate_UseCounterFeature);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GetAndResetTurboProfilingData(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetAndResetTurboProfilingData(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetAndResetTurboProfilingData(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !BasicBlockProfiler::HasData(BasicBlockProfiler::Get(), isolate) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kInvalid,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Runtime Call".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"V8 was not built with v8_enable_builtins_profiling=true".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::large!(stats_stream, stringstream);
    stringstream::ctor(stats_stream);
    let _stats_stream = rt::guard(stats_stream);
    BasicBlockProfiler::Log(BasicBlockProfiler::Get(), isolate, (stats_stream as *mut u8).add(16) as *mut ostream);
    let result: DirectHandle_String_ = {
        rt::temp!(t_1, string);
        DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str({
                stringstream::str__const(t_1.p(), stats_stream);
                t_1.live()
            }),
            allocation_type::kYoung,
        ))
    };
    BasicBlockProfiler::ResetCounts(BasicBlockProfiler::Get(), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_GetAndResetRuntimeCallStats(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetAndResetRuntimeCallStats(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetAndResetRuntimeCallStats(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__Handle_String_(
                Isolate::factory(isolate__),
                message_template::kInvalid,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"Runtime Call".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    c"RCS was disabled at compile-time.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_OrdinaryHasInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OrdinaryHasInstance(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrdinaryHasInstance(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callable = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !Object::OrdinaryHasInstance(isolate, callable, object).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_Typeof(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Typeof(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Typeof(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(Object::TypeOf(isolate, object).op_deref().base.base)
}

pub unsafe fn Runtime_AllowDynamicFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllowDynamicFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllowDynamicFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let global_proxy = DirectHandle_JSObject::new_Tagged_JSObject(
        Tagged_JSObject::new_JSGlobalProxy(JSFunction::global_proxy(target.op_arrow().op_arrow().op_arrow())),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Builtins::AllowDynamicFunction(isolate, target, global_proxy),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_CreateAsyncFromSyncIterator(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateAsyncFromSyncIterator(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateAsyncFromSyncIterator(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sync_iterator_any = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let mut sync_iterator = DirectHandle_JSReceiver::new();
    if !TryCast_JSReceiver_JSAny_DirectHandle(sync_iterator_any, &raw mut sync_iterator) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kSymbolIteratorInvalid)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut next = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(sync_iterator),
        DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::next_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut next)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSAsyncFromSyncIterator(Isolate::factory(isolate), sync_iterator, next).op_deref().base.base,
    )
}

pub unsafe fn Runtime_GetTemplateObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetTemplateObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetTemplateObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let description = DirectHandle_TemplateObjectDescription::new_TemplateObjectDescription(
        RuntimeArguments::at_TemplateObjectDescription(&raw const args, 0),
    );
    let shared_info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(RuntimeArguments::at_SharedFunctionInfo(
        &raw const args,
        1,
    ));
    let slot_id = RuntimeArguments::smi_value_at(&raw const args, 2);
    let native_context = DirectHandle_NativeContext::new_Tagged_NativeContext(
        Context::native_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        TemplateObjectDescription::GetTemplateObject(isolate, native_context, description, shared_info, slot_id)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_ReportMessageFromMicrotask(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ReportMessageFromMicrotask(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReportMessageFromMicrotask(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // Helper to report messages and continue JS execution. This is intended to
    // behave similarly to reporting exceptions which reach the top-level, but
    // allow the JS code to continue.
    let _scope = rt::scoped(HandleScope::new(isolate));
    let exception = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    Isolate::set_exception(isolate, exception.op_deref());
    let no_location: *mut MessageLocation = std::ptr::null_mut::<MessageLocation>();
    let message = Isolate::CreateMessageOrAbort(isolate, exception, no_location);
    MessageHandler::ReportMessage(isolate, no_location, message);
    Isolate::clear_exception(isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GetInitializerFunction(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetInitializerFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetInitializerFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let key = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::class_fields_symbol(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    let initializer = DirectHandle_Object::new_Object(JSReceiver::GetDataProperty_Isolate_ptr(
        isolate,
        constructor,
        DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key),
        AllowAllocation::new(true),
    ));
    initializer.op_deref()
}

pub unsafe fn Runtime_DoubleToStringWithRadix(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DoubleToStringWithRadix(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DoubleToStringWithRadix(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let number = RuntimeArguments::number_value_at(&raw const args, 0);
    let mut radix: i32 = 0;
    rt::check!(
        Object::ToInt32(RuntimeArguments::op_index(&raw const args, 1), &raw mut radix),
        V8_Fatal,
        c"Object::ToInt32(args[1], &radix)"
    );
    rt::large!(chars, [i8; 2200]);
    let buffer = ArrayVector_i8_2200(chars);
    let str_ = DoubleToRadixStringView(number, radix, buffer);
    let result = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        str_,
        allocation_type::kYoung,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_NotifyContextCellStateWillChange(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NotifyContextCellStateWillChange(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NotifyContextCellStateWillChange(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let cell = Cast_ContextCell_HeapObject_Handle(
        RuntimeArguments::at_HeapObject(&raw const args, 0),
        SourceLocation::CurrentIfDebug(),
    );
    DependentCode::DeoptimizeDependencyGroups_ContextCell(
        isolate,
        cell.op_deref(),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kContextCellChangedGroup),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_InvalidateStringWrapperToPrimitiveProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InvalidateStringWrapperToPrimitiveProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InvalidateStringWrapperToPrimitiveProtector(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Protectors::InvalidateStringWrapperToPrimitive(isolate);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_AddLhsIsStringConstantInternalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AddLhsIsStringConstantInternalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddLhsIsStringConstantInternalize(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AddRhsIsStringConstantInternalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AddRhsIsStringConstantInternalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddRhsIsStringConstantInternalize(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}
