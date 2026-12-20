// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-internal.cc

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_maybe::v8_Nothing_135_f3b17;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::opaque::AllowAllocationTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpGTImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_ArrayVector_T_243_ac2ff, base_VectorOf_T_usize_249_a1b3f};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_array::GenericArrayPushVararg;
use crate::src::builtins::superspread::SuperSpreadArgs;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, ExternalArrayType, allocation_type, kDontThrow, kTaggedAligned, kTaggedSize,
};
use crate::src::common::message_template::{MessageTemplateFromInt, message_template};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::macros::IsAligned_i32_i32;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext, StackLimitCheck};
use crate::src::execution::messages::{ErrorUtils, MessageHandler, MessageLocation};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Is_JSReceiver_JSAny, handle_Smi};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::{DoubleToRadixStringView, kDoubleToRadixMaxChars};
use crate::src::objects::casting::{
    TryCast_FixedArray_Object_Handle, TryCast_JSFunction_JSAny_Handle, TryCast_JSReceiver_JSAny_DirectHandle,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, CodeKindToString, code_kind};
use crate::src::objects::contexts::{Context, ContextCell, NativeContext};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS,
    INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS, RAB_GSAB_BIGINT64_ELEMENTS, RAB_GSAB_BIGUINT64_ELEMENTS,
    RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS, RAB_GSAB_INT16_ELEMENTS,
    RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS, RAB_GSAB_UINT32_ELEMENTS,
    RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{GetShouldThrow, Object, UPDATE_WRITE_BARRIER, element_types};
use crate::src::objects::oddball_predicates::{IsNull, IsTheHole, IsUndefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::BytecodeOffset;

pub unsafe fn Runtime_AccessCheck(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AccessCheck(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AccessCheck(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    if !Isolate::MayAccess(
        isolate,
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        object,
    ) {
        let isolate_2 = isolate;
        if Isolate::ReportFailedAccessCheck(isolate, object).IsEmpty() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FatalProcessOutOfMemoryInAllocateRaw(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FatalProcessOutOfMemoryInAllocateRaw(
    args: Arguments<0>,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FatalProcessOutOfMemoryInvalidArrayLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FatalProcessOutOfMemoryInvalidArrayLength(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Heap::FatalProcessOutOfMemory(Isolate::heap(isolate), c"invalid array length".as_ptr())
}

pub unsafe fn Runtime_FatalInvalidSize(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FatalInvalidSize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FatalInvalidSize(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::fatal!(V8_Fatal, c"Invalid size")
}

pub unsafe fn Runtime_Throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_Throw(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Throw(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::Throw(isolate, args.op_index(0), std::ptr::null_mut::<MessageLocation>(), false)
}

pub unsafe fn Runtime_ReThrow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ReThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReThrow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::ReThrow(isolate, args.op_index(0))
}

pub unsafe fn Runtime_ReThrowWithMessage(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ReThrowWithMessage(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReThrowWithMessage(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::ReThrow_Tagged_Object(isolate, args.op_index(0), args.op_index(1))
}

pub unsafe fn Runtime_ThrowStackOverflow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowStackOverflow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowStackOverflow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Isolate::StackOverflow(isolate)
}

pub unsafe fn Runtime_VarargStackOverflow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_VarargStackOverflow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_VarargStackOverflow(
    mut args: Arguments<0>,
    mut isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, 0) {
        return Isolate::StackOverflow(isolate);
    }
    let mut nargs = args.length();
    if nargs >= SuperSpreadArgs::kNumExtraArgs {
        let maybe_receiver = args.at::<JSAny>(nargs.wrapping_sub(SuperSpreadArgs::kReceiverOffsetFromEnd));
        let maybe_target = args.at::<JSAny>(nargs.wrapping_sub(SuperSpreadArgs::kTargetOffsetFromEnd));
        let maybe_arglist = args.at::<Object>(nargs.wrapping_sub(SuperSpreadArgs::kArglistOffsetFromEnd));
        let mut args_length = args.smi_value_at(nargs.wrapping_sub(SuperSpreadArgs::kArglistLengthOffsetFromEnd));
        if (*v8_flags.p()).superspreading.to_bool() {
            let mut target = Handle::<JSFunction>::new();
            let mut arglist = Handle::<FixedArray>::new();
            if TryCast_JSFunction_JSAny_Handle(maybe_target, &raw mut target)
                && Is_JSReceiver_JSAny(maybe_receiver)
                && TryCast_FixedArray_Object_Handle(maybe_arglist, &raw mut arglist)
            {
                let receiver = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSReceiver>(
                    maybe_receiver,
                    SourceLocation::CurrentIfDebug(),
                );
                let GetMergedArglist = __RT_impl_Runtime_VarargStackOverflow_Lambda {
                    nargs: &raw mut nargs,
                    args_length: &raw mut args_length,
                    isolate: &raw mut isolate,
                    arglist: &raw mut arglist,
                    args: &raw mut args,
                };
                if Code::builtin_id(
                    JSFunction::code(
                        target.internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                ) == builtin::ArrayPrototypePush
                {
                    return GenericArrayPushVararg(
                        isolate,
                        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(receiver),
                        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                            __RT_impl_Runtime_VarargStackOverflow_Lambda::call(&raw const GetMergedArglist),
                        ),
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
    pub arglist: *mut Handle<FixedArray>,
    pub args: *mut Arguments<0>,
}

impl __RT_impl_Runtime_VarargStackOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle<FixedArray> {
        let stack_arg_count = (*(*this).nargs).wrapping_sub(SuperSpreadArgs::kNumExtraArgs);
        let total_args = stack_arg_count.wrapping_add(*(*this).args_length);
        if stack_arg_count == 0 {
            return Factory::CopyFixedArrayUpTo(
                Isolate::factory(*(*this).isolate),
                DirectHandle::<FixedArray>::internal_new_T_674_f08ef(*(*this).arglist),
                *(*this).args_length as u32,
                allocation_type::kYoung,
            );
        }
        let merged = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(*(*this).isolate) as *mut FactoryBase<Factory>,
            total_args as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        );
        for i in 0..stack_arg_count {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                merged.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*(*this).args)
                    .at::<Object>(stack_arg_count.wrapping_sub(i).wrapping_sub(1))
                    .internal_op_deref_const_2e33d(),
                kDefaultMode,
            );
        }
        FixedArray::CopyElements(
            merged.internal_op_arrow_const_e867b().op_arrow(),
            *(*this).isolate,
            stack_arg_count as u32,
            (*(*this).arglist).internal_op_deref_const_a21ff(),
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSymbolAsyncIteratorInvalid(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSymbolAsyncIteratorInvalid(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kSymbolAsyncIteratorInvalid)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_TerminateExecution(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_TerminateExecution(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TerminateExecution(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::TerminateExecution(isolate)
}

pub unsafe fn NewError(isolate: *mut Isolate, args: Arguments<0>, constructor_fn: rt::MemberFn) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = args.smi_value_at(0);
    let kMaxMessageArgs: i32 = 3;
    let mut message_args = rt::room!([DirectHandle<Object>; 3]);
    rt::construct_array(&raw mut message_args as *mut DirectHandle<Object>, rt::len(&raw const message_args), |e_1| {
        *e_1 = DirectHandle::<Object>::new()
    });
    let mut num_message_args: i32 = 0;
    while num_message_args < kMaxMessageArgs
        && args.length() > num_message_args.wrapping_add(1)
        && !IsTheHole(args.op_index(num_message_args.wrapping_add(1)))
    {
        *(&raw mut message_args as *mut DirectHandle<Object>).offset(num_message_args as isize) =
            DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(num_message_args.wrapping_add(1)));
        num_message_args = num_message_args.wrapping_add(1);
    }
    let message_id = MessageTemplateFromInt(message_id_smi);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewError_DirectHandle_JSFunction_MessageTemplate_Vector_(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(constructor_fn.get::<unsafe fn(
                *mut Isolate,
            )
                -> Handle<JSFunction>, _>(
                isolate
            )(constructor_fn.adjust(isolate))),
            message_id,
            base_VectorOf_T_usize_249_a1b3f::<DirectHandle<Object>>(
                &raw mut message_args as *mut DirectHandle<Object>,
                num_message_args as usize,
            )
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn ThrowError(isolate: *mut Isolate, args: Arguments<0>, constructor_fn: rt::MemberFn) -> Tagged_Object {
    Isolate::Throw(isolate, NewError(isolate, args, constructor_fn), std::ptr::null_mut::<MessageLocation>(), false)
}

pub unsafe fn Runtime_ThrowRangeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowRangeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowRangeError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
        let message_id_smi = args.smi_value_at(0);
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
        rt::MemberFn::new(Isolate::range_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn Runtime_ThrowTypeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowTypeError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    ThrowError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn Runtime_ThrowTypeErrorIfStrict(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowTypeErrorIfStrict(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowTypeErrorIfStrict(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    if GetShouldThrow(isolate, v8_Nothing_135_f3b17()) == kDontThrow {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    ThrowError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowInvalidTypedArrayAlignment(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowInvalidTypedArrayAlignment(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(args.at::<Map>(0));
    let problem_string = args.at::<String_>(1);
    let kind = Map::elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let type_ = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ElementsKindToType(kind),
        allocation_type::kYoung,
    );
    let mut external_type: ExternalArrayType = 0;
    let mut size: usize = 0;
    Factory::TypeAndSizeForElementsKind(kind, &raw mut external_type, &raw mut size);
    let element_size = Handle::<Object>::new_T_172::<Smi>(handle_Smi(Smi::FromInt(size as i32), isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_Handle_String__b82b(
                Isolate::factory(isolate_2),
                message_template::kInvalidTypedArrayAlignment,
                problem_string,
                type_,
                element_size,
            )
            .internal_op_deref_const_a21ff()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_UnwindAndFindExceptionHandler(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_UnwindAndFindExceptionHandler(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Isolate::UnwindAndFindHandler(isolate)
}

pub unsafe fn Runtime_PropagateException(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PropagateException(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PropagateException(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
}

pub unsafe fn Runtime_ThrowReferenceError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowReferenceError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowReferenceError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<Object>(0);
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError_Handle_Object(Isolate::factory(isolate_2), message_template::kNotDefined, name)
                .internal_op_deref_const_a21ff()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowAccessedUninitializedVariable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowAccessedUninitializedVariable(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<Object>(0);
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError_Handle_Object(
                Isolate::factory(isolate_2),
                message_template::kAccessedUninitializedVariable,
                name,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_NewError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let template_index = args.smi_value_at(0);
    let arg0 = args.at::<Object>(1);
    let message_template = MessageTemplateFromInt(template_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewError_Handle_Object(Isolate::factory(isolate), message_template, arg0)
            .internal_op_deref_const_a21ff()
            .base
            .base,
    )
}

pub unsafe fn Runtime_NewTypeError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewTypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewTypeError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    NewError(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn Runtime_NewReferenceError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewReferenceError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewReferenceError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let template_index = args.smi_value_at(0);
    let message_template = MessageTemplateFromInt(template_index);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewReferenceError(Isolate::factory(isolate), message_template)
            .internal_op_deref_const_a21ff()
            .base
            .base,
    )
}

pub unsafe fn Runtime_ThrowInvalidStringLength(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowInvalidStringLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowInvalidStringLength(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Factory::NewInvalidStringLengthError(Isolate::factory(isolate_2)).internal_op_deref_const_1a7e3(),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowIteratorResultNotAnObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowIteratorResultNotAnObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowIteratorResultNotAnObject(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = args.at::<Object>(0);
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_Object(
                Isolate::factory(isolate_2),
                message_template::kIteratorResultNotAnObject,
                value,
            )
            .internal_op_deref_const_a21ff()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowThrowMethodMissing(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowThrowMethodMissing(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kThrowMethodMissing)
                .internal_op_deref_const_a21ff()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSymbolIteratorInvalid(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSymbolIteratorInvalid(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kSymbolIteratorInvalid)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowNoAccess(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowNoAccess(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowNoAccess(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(verwaest): We would like to throw using the calling context instead
    // of the entered context but we don't currently have access to that.
    let impl_ = Isolate::handle_scope_implementer(isolate);
    rt::local!(save, SaveAndSwitchContext);
    SaveAndSwitchContext::ctor(
        save,
        isolate,
        internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
            Context::native_context(
                HandleScopeImplementer::LastEnteredContext(impl_).op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const Context,
            ),
        ),
    );
    let _save = rt::guard(save);
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kNoAccess)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowNotConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowNotConstructor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowNotConstructor(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = args.at::<Object>(0);
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_Object(Isolate::factory(isolate_2), message_template::kNotConstructor, object)
                .internal_op_deref_const_a21ff()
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowTargetNonFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowTargetNonFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = args.at::<Object>(0);
    let target = args.at::<String_>(1);
    let type_ = Object::TypeOf(isolate, DirectHandle::<Object>::internal_new_T_674_f08ef(object));
    let msg: Handle<String_> = if IsNull(object.internal_op_deref_const_2e33d()) {
        // "which is null"
        Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_null_string_26a5c(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    } else if IsUndefined(object.internal_op_deref_const_2e33d()) {
        // "which is undefined"
        Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_undefined_string_21d3e(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    } else if String_::Equals(
        FactoryBase::<Factory>::internal_object_string_4e092(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            .internal_op_arrow_const_e867b()
            .op_arrow() as *const String_,
        type_.internal_op_deref_const_a21ff(),
    ) {
        // "which is an object"
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"an object".as_ptr(),
            allocation_type::kYoung,
        )
    } else {
        // "which is a typeof arg"
        FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"a ".as_ptr(),
                allocation_type::kYoung,
            ),
            type_,
            allocation_type::kYoung,
        )
        .ToHandleChecked()
    };
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__ae2f(
                Isolate::factory(isolate_2),
                message_template::kTargetNonFunction,
                target,
                object,
                msg,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_StackGuard(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StackGuard(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StackGuard(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HandleNoHeapWritesInterrupts(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HandleNoHeapWritesInterrupts(
    args: Arguments<0>,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StackGuardWithGap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StackGuardWithGap(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let gap = args.positive_smi_value_at(0);
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::JsHasOverflowed(&raw const check, gap as usize) {
        return Isolate::StackOverflow(isolate);
    }
    StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect)
}

pub unsafe fn BytecodeBudgetInterruptWithStackCheck(
    isolate: *mut Isolate,
    args: *mut Arguments<0>,
    code_kind: CodeKind,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*args).at::<JSFunction>(0));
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
    args: *mut Arguments<0>,
    code_kind: CodeKind,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*args).at::<JSFunction>(0));
    JSFunction::TraceOptimizationStatus(
        function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition(
    mut args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterruptWithStackCheck(isolate, &raw mut args, code_kind::INTERPRETED_FUNCTION)
}

pub unsafe fn Runtime_BytecodeBudgetInterrupt_Ignition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterrupt_Ignition(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterrupt_Ignition(
    mut args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::INTERPRETED_FUNCTION)
}

pub unsafe fn Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug(
    mut args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterruptWithStackCheck(isolate, &raw mut args, code_kind::BASELINE)
}

pub unsafe fn Runtime_BytecodeBudgetInterrupt_Sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterrupt_Sparkplug(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterrupt_Sparkplug(
    mut args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::BASELINE)
}

pub unsafe fn Runtime_BytecodeBudgetInterrupt_Maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetInterrupt_Maglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetInterrupt_Maglev(
    mut args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::MAGLEV)
}

pub unsafe fn Runtime_BytecodeBudgetLoopInterrupt_Maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BytecodeBudgetLoopInterrupt_Maglev(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BytecodeBudgetLoopInterrupt_Maglev(
    mut args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let osr_offset = BytecodeOffset::new(args.smi_value_at(1));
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
            __Cr_optional_15d95::<BytecodeOffset>::__Cr_new_T_389_124fd(osr_offset),
        );
    }
    BytecodeBudgetInterrupt(isolate, &raw mut args, code_kind::MAGLEV)
}

pub unsafe fn Runtime_AllocateInYoungGeneration(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AllocateInYoungGeneration(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateInYoungGeneration(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = args.smi_value_at(0);
    let flags = args.smi_value_at(1);
    rt::check!(IsAligned_i32_i32(size, kTaggedSize), V8_Fatal, c"IsAligned(size, kTaggedSize)");
    let _cmp = CmpGTImpl_i32_i32(size, 0);
    rt::check!(_cmp, V8_Fatal, c"size > 0");
    // TODO(v8:9472): Until double-aligned allocation is fixed for new-space
    // allocations, don't request it.
    let alignment = kTaggedAligned;
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewFillerObject(
            Isolate::factory(isolate),
            size,
            alignment,
            allocation_type::kYoung,
            allocation_origin::kGeneratedCode,
        )
        .internal_op_deref_const_e170f()
        .base,
    )
}

pub unsafe fn Runtime_AllocateInOldGeneration(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AllocateInOldGeneration(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateInOldGeneration(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = args.smi_value_at(0);
    let flags = args.smi_value_at(1);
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
        .internal_op_deref_const_e170f()
        .base,
    )
}

pub unsafe fn Runtime_AllocateInSharedHeap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AllocateInSharedHeap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateInSharedHeap(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = args.smi_value_at(0);
    let flags = args.smi_value_at(1);
    let alignment = flags as AllocationAlignment;
    rt::check!(IsAligned_i32_i32(size, kTaggedSize), V8_Fatal, c"IsAligned(size, kTaggedSize)");
    let _cmp = CmpGTImpl_i32_i32(size, 0);
    rt::check!(_cmp, V8_Fatal, c"size > 0");
    let result = Factory::NewFillerObject(
        Isolate::factory(isolate),
        size,
        alignment,
        allocation_type::kSharedOld,
        allocation_origin::kGeneratedCode,
    )
    .internal_op_deref_const_e170f();
    Tagged_Object::new_TaggedImpl_1_usize(result.base)
}

pub unsafe fn Runtime_AllocateByteArray(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AllocateByteArray(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateByteArray(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let length = args.positive_smi_value_at(0);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            allocation_type::kYoung,
            kTaggedAligned,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ThrowIteratorError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowIteratorError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowIteratorError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            ErrorUtils::NewIteratorError(isolate, object).internal_op_deref_const_6bcd5().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowSpreadArgError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSpreadArgError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSpreadArgError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let message_id_smi = args.smi_value_at(0);
    let message_id = MessageTemplateFromInt(message_id_smi);
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    ErrorUtils::ThrowSpreadArgError(isolate, message_id, object)
}

pub unsafe fn Runtime_ThrowCalledNonCallable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowCalledNonCallable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowCalledNonCallable(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            ErrorUtils::NewCalledNonCallableError(isolate, object).internal_op_deref_const_6bcd5().base.base,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstructedNonConstructable(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstructedNonConstructable(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    Isolate::Throw(
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(
            ErrorUtils::NewConstructedNonConstructable(isolate, object).internal_op_deref_const_6bcd5().base.base,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowPatternAssignmentNonCoercible(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowPatternAssignmentNonCoercible(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    ErrorUtils::ThrowLoadFromNullOrUndefined(isolate, object, MaybeDirectHandle::<Object>::new())
}

pub unsafe fn Runtime_ThrowConstructorReturnedNonObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstructorReturnedNonObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstructorReturnedNonObject(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kDerivedConstructorReturnedNonObject)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

/// ES6 section 7.3.17 CreateListFromArrayLike (obj)
pub unsafe fn Runtime_CreateListFromArrayLike(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // ES6 section 7.3.17 CreateListFromArrayLike (obj)
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateListFromArrayLike(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateListFromArrayLike(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let mut result = DirectHandle::<FixedArray>::new();
    let isolate_2 = isolate;
    if !Object::CreateListFromArrayLike(isolate, object, element_types::kAll)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_IncrementUseCounter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IncrementUseCounter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IncrementUseCounter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let counter = args.smi_value_at(0);
    Isolate::CountUsage(isolate, counter as Isolate_UseCounterFeature);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_GetAndResetTurboProfilingData(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetAndResetTurboProfilingData(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetAndResetTurboProfilingData(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !BasicBlockProfiler::HasData(BasicBlockProfiler::Get(), isolate) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                    Isolate::factory(isolate_2),
                    message_template::kInvalid,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Runtime Call".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"V8 was not built with v8_enable_builtins_profiling=true".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(stats_stream, stringstream);
    stringstream::ctor(stats_stream);
    let _stats_stream = rt::guard(stats_stream);
    BasicBlockProfiler::Log(BasicBlockProfiler::Get(), isolate, (stats_stream as *mut u8).add(16) as *mut ostream);
    let result: DirectHandle<String_> = {
        rt::temp!(t_1, string);
        DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_1.p(), stats_stream);
                    t_1.live()
                }),
                allocation_type::kYoung,
            ),
        )
    };
    BasicBlockProfiler::ResetCounts(BasicBlockProfiler::Get(), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_GetAndResetRuntimeCallStats(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetAndResetRuntimeCallStats(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetAndResetRuntimeCallStats(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // RCS has to be enabled with v8_enable_runtime_call_stats = true.
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kInvalid,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Runtime Call".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"RCS was disabled at compile-time.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_OrdinaryHasInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OrdinaryHasInstance(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OrdinaryHasInstance(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callable = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    let mut result = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::OrdinaryHasInstance(isolate, callable, object).internal_To_T_const_80_722a3(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}

pub unsafe fn Runtime_Typeof(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_Typeof(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Typeof(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    Tagged_Object::new_TaggedImpl_1_usize(Object::TypeOf(isolate, object).internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_AllowDynamicFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AllowDynamicFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllowDynamicFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let global_proxy = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Tagged_c3d49::<JSObject, Tagged_HeapObject>::internal_new_T_768_2b277::<JSGlobalProxy>(
            JSFunction::global_proxy(target.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Builtins::AllowDynamicFunction(isolate, target, global_proxy),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_CreateAsyncFromSyncIterator(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateAsyncFromSyncIterator(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateAsyncFromSyncIterator(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sync_iterator_any = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let mut sync_iterator = DirectHandle::<JSReceiver>::new();
    if !TryCast_JSReceiver_JSAny_DirectHandle(sync_iterator_any, &raw mut sync_iterator) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kSymbolIteratorInvalid)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut next = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !Object::GetProperty_Isolate_ptr(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(sync_iterator),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_next_string_57aa9(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut next)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSAsyncFromSyncIterator(Isolate::factory(isolate), sync_iterator, next)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_GetTemplateObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetTemplateObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetTemplateObject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let description =
        DirectHandle::<TemplateObjectDescription>::internal_new_T_674_f08ef(args.at::<TemplateObjectDescription>(0));
    let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(args.at::<SharedFunctionInfo>(1));
    let slot_id = args.smi_value_at(2);
    let native_context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
        Context::native_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        TemplateObjectDescription::GetTemplateObject(isolate, native_context, description, shared_info, slot_id)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_ReportMessageFromMicrotask(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ReportMessageFromMicrotask(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ReportMessageFromMicrotask(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Helper to report messages and continue JS execution. This is intended to
    // behave similarly to reporting exceptions which reach the top-level, but
    // allow the JS code to continue.
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Valid context is required for reporting an unhandled exception.
    let exception = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    Isolate::set_exception(isolate, exception.internal_op_deref_const_1a7e3());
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetInitializerFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetInitializerFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let key =
        DirectHandle::<Symbol>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_class_fields_symbol_0dead(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    let initializer = DirectHandle::<Object>::internal_new_T_674_f08ef(JSReceiver::GetDataProperty_Isolate_ptr(
        isolate,
        constructor,
        DirectHandle::<Name>::new_T_669::<Symbol>(key),
        StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
    ));
    initializer.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_DoubleToStringWithRadix(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DoubleToStringWithRadix(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DoubleToStringWithRadix(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let number = args.number_value_at(0);
    let mut radix: i32 = 0;
    rt::check!(Object::ToInt32(args.op_index(1), &raw mut radix), V8_Fatal, c"Object::ToInt32(args[1], &radix)");
    rt::local!(chars, [i8; kDoubleToRadixMaxChars as usize]);
    let buffer = base_ArrayVector_T_243_ac2ff::<i8, 2200>(chars);
    let str_ = DoubleToRadixStringView(number, radix, buffer);
    let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str_,
            allocation_type::kYoung,
        ),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_NotifyContextCellStateWillChange(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NotifyContextCellStateWillChange(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NotifyContextCellStateWillChange(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let cell = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, ContextCell>(
        args.at::<HeapObject>(0),
        SourceLocation::CurrentIfDebug(),
    );
    DependentCode::DeoptimizeDependencyGroups_ContextCell(
        isolate,
        cell.internal_op_deref_const_a21ff(),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kContextCellChangedGroup),
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_InvalidateStringWrapperToPrimitiveProtector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_InvalidateStringWrapperToPrimitiveProtector(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InvalidateStringWrapperToPrimitiveProtector(
    args: Arguments<0>,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AddLhsIsStringConstantInternalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddLhsIsStringConstantInternalize(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // Lowered to a builtin call instead.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AddRhsIsStringConstantInternalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AddRhsIsStringConstantInternalize(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddRhsIsStringConstantInternalize(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // Lowered to a builtin call instead.
    rt::fatal!(V8_Fatal, c"unreachable code")
}
