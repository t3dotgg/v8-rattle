// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-internal.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::optional::optional;
use crate::lib::ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_gt, fatal, fatal_no_security_impact, unreachable};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::{Vector, array_vector, vector_of_with_size};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::builtins_array::generic_array_push_vararg;
use crate::src::builtins::superspread::SuperSpreadArgs;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, ExternalArrayType, ShouldThrow, TAGGED_SIZE,
};
use crate::src::common::message_template::{MessageTemplate, message_template_from_int};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::macros::is_aligned_i32_i32;
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, SaveAndSwitchContext, StackLimitCheck, assign_return_failure_on_exception_2, return_result_or_failure,
    return_result_or_failure_2, throw_new_error_return_failure,
};
use crate::src::execution::messages::{ErrorUtils, MessageHandler, MessageLocation};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle, is_js_any};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::{DOUBLE_TO_RADIX_MAX_CHARS, double_to_radix_string_view};
use crate::src::objects::casting::{cast, try_cast_direct_handle_union, try_cast_handle, try_cast_js_any};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_to_string};
use crate::src::objects::contexts::{Context, ContextCell};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{
    CastTraitsJSFunction, CastTraitsJSReceiver, ElementTypes, Object, WriteBarrierMode, get_should_throw,
};
use crate::src::objects::oddball_predicates::{is_null_object, is_the_hole_object, is_undefined_object};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::BytecodeOffset;
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::DOUBLE_SIZE, src::copies::base::macros::is_aligned_usize_i32,
    src::objects::heap_object::is_context_heap_object,
};

pub unsafe fn runtime_access_check(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_access_check_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_access_check_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<JSObject>(0));
    if !Isolate::may_access(isolate, DirectHandle::from_handle(Isolate::native_context(isolate)), object) {
        if Isolate::report_failed_access_check(isolate, object).is_empty() {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        unreachable!();
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_fatal_process_out_of_memory_in_allocate_raw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_fatal_process_out_of_memory_in_allocate_raw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_fatal_process_out_of_memory_in_allocate_raw_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    Heap::fatal_process_out_of_memory(Isolate::heap_mut(isolate), c"CodeStubAssembler::AllocateRaw".as_ptr())
}

pub unsafe fn runtime_fatal_process_out_of_memory_invalid_array_length(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_fatal_process_out_of_memory_invalid_array_length_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_fatal_process_out_of_memory_invalid_array_length_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    Heap::fatal_process_out_of_memory(Isolate::heap_mut(isolate), c"invalid array length".as_ptr())
}

pub unsafe fn runtime_fatal_invalid_size(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_fatal_invalid_size_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_fatal_invalid_size_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    fatal!(c"Invalid size")
}

pub unsafe fn runtime_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    Isolate::throw(isolate, args.index(0), ptr::null_mut(), false)
}

pub unsafe fn runtime_re_throw(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_re_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_re_throw_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    Isolate::re_throw(isolate, args.index(0))
}

pub unsafe fn runtime_re_throw_with_message(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_re_throw_with_message_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_re_throw_with_message_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    Isolate::re_throw_with_message(isolate, args.index(0), args.index(1))
}

pub unsafe fn runtime_throw_stack_overflow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_stack_overflow_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_LE(0, args.length());
pub unsafe fn runtime_throw_stack_overflow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    Isolate::stack_overflow(isolate)
}

pub unsafe fn runtime_vararg_stack_overflow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_vararg_stack_overflow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_vararg_stack_overflow_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
        return Isolate::stack_overflow(isolate);
    }
    let nargs = args.length();
    if nargs >= SuperSpreadArgs::NUM_EXTRA_ARGS {
        let maybe_receiver = args.at::<JSAny>(nargs.wrapping_sub(SuperSpreadArgs::RECEIVER_OFFSET_FROM_END));
        let maybe_target = args.at::<JSAny>(nargs.wrapping_sub(SuperSpreadArgs::TARGET_OFFSET_FROM_END));
        let maybe_arglist = args.at::<Object>(nargs.wrapping_sub(SuperSpreadArgs::ARGLIST_OFFSET_FROM_END));
        let args_length = args.smi_value_at(nargs.wrapping_sub(SuperSpreadArgs::ARGLIST_LENGTH_OFFSET_FROM_END));
        if V8_FLAGS.superspreading.to_value() {
            let mut target = Handle::<JSFunction>::new();
            let mut arglist = Handle::<FixedArray>::new();
            if try_cast_js_any::<_, CastTraitsJSFunction>(maybe_target, &raw mut target)
                && is_js_any::<JSReceiver, CastTraitsJSReceiver>(maybe_receiver)
                && try_cast_handle::<_, _, TaggedObject>(maybe_arglist, &raw mut arglist)
            {
                let receiver = cast::<JSReceiver, JSAny, _, Handle<JSReceiver>>(maybe_receiver);
                let arglist = &raw const arglist;
                let get_merged_arglist = move || -> Handle<FixedArray> {
                    let stack_arg_count = nargs.wrapping_sub(SuperSpreadArgs::NUM_EXTRA_ARGS);
                    let total_args = stack_arg_count.wrapping_add(args_length);
                    if stack_arg_count == 0 {
                        return Factory::copy_fixed_array_up_to(
                            Isolate::factory(isolate),
                            DirectHandle::from_handle(*arglist),
                            args_length as u32,
                            AllocationType::Young,
                        );
                    }
                    let merged = FactoryBase::<Factory>::new_fixed_array(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        total_args as u32,
                        AllocationType::Young,
                        AllocationHint::new(),
                    );
                    for i in 0..stack_arg_count {
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            merged.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            i as u32,
                            args.at::<Object>(stack_arg_count - i - 1).deref_object(),
                            DEFAULT_MODE,
                        );
                    }
                    FixedArray::copy_elements(
                        merged.arrow().arrow(),
                        isolate,
                        stack_arg_count as u32,
                        (*arglist).deref(),
                        0,
                        args_length as u32,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    merged
                };
                if Code::builtin_id(JSFunction::code(target.arrow().arrow(), IsolateForSandbox::new(isolate)).arrow())
                    == builtin::ArrayPrototypePush
                {
                    return generic_array_push_vararg(
                        isolate,
                        DirectHandle::from_handle(receiver),
                        DirectHandle::from_handle(get_merged_arglist()),
                    );
                }
            }
        }
    }
    Isolate::stack_overflow(isolate)
}

pub unsafe fn runtime_throw_symbol_async_iterator_invalid(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_symbol_async_iterator_invalid_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_symbol_async_iterator_invalid_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::SymbolAsyncIteratorInvalid));
}

pub unsafe fn runtime_terminate_execution(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_terminate_execution_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_terminate_execution_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    Isolate::terminate_execution(isolate)
}

pub unsafe fn new_error(isolate: *mut Isolate, args: RuntimeArguments, constructor_fn: rt::MemberFn) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(1, args.length());
    let message_id_smi = args.smi_value_at(0);
    let max_message_args: i32 = 3;
    let mut message_args = rt::room!([DirectHandle<Object>; 3]);
    rt::construct_array(&raw mut message_args as *mut DirectHandle<Object>, rt::len(&raw const message_args), |e_1| {
        *e_1 = DirectHandle::<Object>::new()
    });
    let mut num_message_args: i32 = 0;
    while num_message_args < max_message_args
        && args.length() > num_message_args + 1
        && !is_the_hole_object(args.index(num_message_args + 1))
    {
        *(&raw mut message_args as *mut DirectHandle<Object>).offset(num_message_args as isize) =
            DirectHandle::from_handle(args.at::<Object>(num_message_args + 1));
        num_message_args += 1;
    }
    let message_id = message_template_from_int(message_id_smi);
    TaggedObject::from_tagged_impl(
        Factory::new_error_js_function_with_args(
            Isolate::factory(isolate),
            DirectHandle::from_handle(constructor_fn.get::<unsafe fn(*mut Isolate) -> Handle<JSFunction>, _>(isolate)(
                constructor_fn.adjust(isolate),
            )),
            message_id,
            vector_of_with_size::<_, Vector<DirectHandle<Object>>>(
                &raw mut message_args as *mut DirectHandle<Object>,
                num_message_args as usize,
            )
            .to_vector(),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn throw_error(isolate: *mut Isolate, args: RuntimeArguments, constructor_fn: rt::MemberFn) -> TaggedObject {
    Isolate::throw(isolate, new_error(isolate, args, constructor_fn), ptr::null_mut(), false)
}

pub unsafe fn runtime_throw_range_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_range_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_range_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
        // DCHECK_LE(1, args.length());
        let message_id_smi = args.smi_value_at(0);
        // If the result of a BigInt computation is truncated to 64 bit, Turbofan
        // can sometimes truncate intermediate results already, which can prevent
        // those from exceeding the maximum length, effectively preventing a
        // range_error from being thrown. As this is a performance optimization, this
        // behavior is accepted. To prevent the correctness fuzzer from detecting
        // this difference, we crash the program.
        if matches!(message_template_from_int(message_id_smi), MessageTemplate::BigIntTooBig) {
            fatal_no_security_impact(c"Aborting on invalid BigInt length".as_ptr(), rt::va!());
        }
    }
    throw_error(
        isolate,
        args,
        rt::MemberFn::new(Isolate::range_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn runtime_throw_type_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_type_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    throw_error(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn runtime_throw_type_error_if_strict(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_type_error_if_strict_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_type_error_if_strict_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    if matches!(get_should_throw(isolate, nothing_should_throw()), ShouldThrow::DontThrow) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    throw_error(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn elements_kind_to_type(fixed_elements_kind: ElementsKind) -> *const i8 {
    match fixed_elements_kind {
        ElementsKind::UINT8_ELEMENTS => c"Uint8Array".as_ptr(),
        ElementsKind::INT8_ELEMENTS => c"Int8Array".as_ptr(),
        ElementsKind::UINT16_ELEMENTS => c"Uint16Array".as_ptr(),
        ElementsKind::INT16_ELEMENTS => c"Int16Array".as_ptr(),
        ElementsKind::UINT32_ELEMENTS => c"Uint32Array".as_ptr(),
        ElementsKind::INT32_ELEMENTS => c"Int32Array".as_ptr(),
        ElementsKind::BIGUINT64_ELEMENTS => c"BigUint64Array".as_ptr(),
        ElementsKind::BIGINT64_ELEMENTS => c"BigInt64Array".as_ptr(),
        ElementsKind::UINT8_CLAMPED_ELEMENTS => c"Uint8ClampedArray".as_ptr(),
        ElementsKind::FLOAT32_ELEMENTS => c"Float32Array".as_ptr(),
        ElementsKind::FLOAT64_ELEMENTS => c"Float64Array".as_ptr(),
        ElementsKind::FLOAT16_ELEMENTS => c"Float16Array".as_ptr(),
        ElementsKind::RAB_GSAB_UINT8_ELEMENTS => c"Uint8Array".as_ptr(),
        ElementsKind::RAB_GSAB_INT8_ELEMENTS => c"Int8Array".as_ptr(),
        ElementsKind::RAB_GSAB_UINT16_ELEMENTS => c"Uint16Array".as_ptr(),
        ElementsKind::RAB_GSAB_INT16_ELEMENTS => c"Int16Array".as_ptr(),
        ElementsKind::RAB_GSAB_UINT32_ELEMENTS => c"Uint32Array".as_ptr(),
        ElementsKind::RAB_GSAB_INT32_ELEMENTS => c"Int32Array".as_ptr(),
        ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS => c"BigUint64Array".as_ptr(),
        ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS => c"BigInt64Array".as_ptr(),
        ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS => c"Uint8ClampedArray".as_ptr(),
        ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS => c"Float32Array".as_ptr(),
        ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS => c"Float64Array".as_ptr(),
        ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS => c"Float16Array".as_ptr(),
        _ => unreachable!(),
    }
}

pub unsafe fn runtime_throw_invalid_typed_array_alignment(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_invalid_typed_array_alignment_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_invalid_typed_array_alignment_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let map = DirectHandle::from_handle(args.at::<Map>(0));
    let problem_string = args.at::<String>(1);
    let kind = Map::elements_kind(map.arrow().arrow().arrow());
    let type_ = FactoryBase::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        elements_kind_to_type(kind),
        AllocationType::Young,
    );
    let mut external_type: ExternalArrayType = 0;
    let mut size: usize = 0;
    Factory::type_and_size_for_elements_kind(kind, &raw mut external_type, &raw mut size);
    let element_size = Handle::<Object>::from_handle(handle::<Smi, TaggedSmi>(Smi::from_int(size as i32), isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_range_error_with_3_args_string_handle(
                Isolate::factory(isolate),
                MessageTemplate::InvalidTypedArrayAlignment,
                problem_string,
                type_,
                element_size,
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    );
}

pub unsafe fn runtime_unwind_and_find_exception_handler(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_unwind_and_find_exception_handler_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_EQ(0, args.length());
pub unsafe fn runtime_unwind_and_find_exception_handler_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    Isolate::unwind_and_find_handler(isolate)
}

pub unsafe fn runtime_propagate_exception(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_propagate_exception_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_EQ(0, args.length());
// DCHECK(isolate->has_exception());
pub unsafe fn runtime_propagate_exception_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
}

pub unsafe fn runtime_throw_reference_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_reference_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_reference_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<Object>(0);
    throw_new_error_return_failure!(isolate, new_reference_error_with_args_object(MessageTemplate::NotDefined, name));
}

pub unsafe fn runtime_throw_accessed_uninitialized_variable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_accessed_uninitialized_variable_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_accessed_uninitialized_variable_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<Object>(0);
    throw_new_error_return_failure!(
        isolate,
        new_reference_error_with_args_object(MessageTemplate::AccessedUninitializedVariable, name)
    );
}

pub unsafe fn runtime_new_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let template_index = args.smi_value_at(0);
    let arg0 = args.at::<Object>(1);
    let message_template = message_template_from_int(template_index);
    TaggedObject::from_tagged_impl(
        Factory::new_error_with_args_object(Isolate::factory(isolate), message_template, arg0).deref().base.base,
    )
}

pub unsafe fn runtime_new_type_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_type_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_type_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    new_error(
        isolate,
        args,
        rt::MemberFn::new(Isolate::type_error_function as unsafe fn(*mut Isolate) -> Handle<JSFunction>),
    )
}

pub unsafe fn runtime_new_reference_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_reference_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_reference_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let template_index = args.smi_value_at(0);
    let message_template = message_template_from_int(template_index);
    TaggedObject::from_tagged_impl(
        Factory::new_reference_error(Isolate::factory(isolate), message_template).deref().base.base,
    )
}

pub unsafe fn runtime_throw_invalid_string_length(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_invalid_string_length_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_invalid_string_length_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        Factory::new_invalid_string_length_error(Isolate::factory(isolate)).deref_object(),
        ptr::null_mut(),
        false,
    );
}

pub unsafe fn runtime_throw_iterator_result_not_an_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_iterator_result_not_an_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_iterator_result_not_an_object_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let value = args.at::<Object>(0);
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_args_object_handle(MessageTemplate::IteratorResultNotAnObject, value)
    );
}

pub unsafe fn runtime_throw_throw_method_missing(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_throw_method_missing_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_throw_method_missing_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::ThrowMethodMissing));
}

pub unsafe fn runtime_throw_symbol_iterator_invalid(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_symbol_iterator_invalid_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_symbol_iterator_invalid_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::SymbolIteratorInvalid));
}

pub unsafe fn runtime_throw_no_access(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_no_access_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_no_access_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // TODO(verwaest): We would like to throw using the calling context instead
    // of the entered context but we don't currently have access to that.
    let impl_ = Isolate::handle_scope_implementer(isolate);
    rt::object!(
        save = SaveAndSwitchContext::construct(
            isolate,
            <Tagged<Context>>::from_tagged(Context::native_context(
                HandleScopeImplementer::last_entered_context(impl_).arrow().arrow().arrow() as *const Context
            ))
        )
    );
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::NoAccess));
}

pub unsafe fn runtime_throw_not_constructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_not_constructor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_not_constructor_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = args.at::<Object>(0);
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_args_object_handle(MessageTemplate::NotConstructor, object)
    );
}

pub unsafe fn runtime_throw_target_non_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_target_non_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_target_non_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = args.at::<Object>(0);
    let target = args.at::<String>(1);
    let type_ = Object::type_of(isolate, DirectHandle::from_handle(object));
    let msg: Handle<String> = if is_null_object(object.deref_object()) {
        // "which is null"
        Handle::<String>::from_handle(FactoryBase::null_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    } else if is_undefined_object(object.deref_object()) {
        // "which is undefined"
        Handle::<String>::from_handle(FactoryBase::<Factory>::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    } else if String::equals(
        FactoryBase::object_string_2::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>).arrow().arrow()
            as *const String,
        type_.deref(),
    ) {
        // "which is an object"
        FactoryBase::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"an object".as_ptr(),
            AllocationType::Young,
        )
    } else {
        // "which is a typeof arg"
        FactoryBase::<Factory>::new_cons_string_left_handle(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            FactoryBase::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"a ".as_ptr(),
                AllocationType::Young,
            ),
            type_,
            AllocationType::Young,
        )
        .to_handle_checked()
    };
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_3_args_string_handle(
                Isolate::factory(isolate),
                MessageTemplate::TargetNonFunction,
                target,
                object,
                msg,
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    );
}

pub unsafe fn runtime_stack_guard(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_stack_guard_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_stack_guard_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
        return Isolate::stack_overflow(isolate);
    }
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect)
}

pub unsafe fn runtime_handle_no_heap_writes_interrupts(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_handle_no_heap_writes_interrupts_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_handle_no_heap_writes_interrupts_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
        return Isolate::stack_overflow(isolate);
    }
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::NoHeapWrites)
}

pub unsafe fn runtime_stack_guard_with_gap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_stack_guard_with_gap_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_stack_guard_with_gap_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(args.length(), 1);
    let gap = args.positive_smi_value_at(0);
    // First check if this is a real stack overflow.
    let check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, gap as usize) {
        return Isolate::stack_overflow(isolate);
    }
    StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect)
}

pub unsafe fn bytecode_budget_interrupt_with_stack_check(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    code_kind: CodeKind,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = DirectHandle::from_handle((*args).at::<JSFunction>(0));
    // Check for stack interrupts here so that we can fold the interrupt check
    // into bytecode budget interrupts.
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
        // We ideally wouldn't actually get StackOverflows here, since we stack
        // check on bytecode entry, but it's possible that this check fires due to
        // the runtime function call being what overflows the stack.
        return Isolate::stack_overflow(isolate);
    } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
        let return_value = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
        if !is_undefined_object(return_value) {
            return return_value;
        }
    }
    TieringManager::on_interrupt_tick(Isolate::tiering_manager(isolate), function, code_kind);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn bytecode_budget_interrupt(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    code_kind: CodeKind,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK(args.length() == 1 || (code_kind == CodeKind::MAGLEV && args.length() == 2));
    let function = DirectHandle::from_handle((*args).at::<JSFunction>(0));
    JSFunction::trace_optimization_status(
        function.arrow().arrow().arrow(),
        c"budget from %s".as_ptr(),
        rt::va!(code_kind_to_string(code_kind)),
    );
    TieringManager::on_interrupt_tick(Isolate::tiering_manager(isolate), function, code_kind);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_bytecode_budget_interrupt_with_stack_check_ignition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bytecode_budget_interrupt_with_stack_check_ignition_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bytecode_budget_interrupt_with_stack_check_ignition_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    bytecode_budget_interrupt_with_stack_check(isolate, &raw mut args, CodeKind::INTERPRETED_FUNCTION)
}

pub unsafe fn runtime_bytecode_budget_interrupt_ignition(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bytecode_budget_interrupt_ignition_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bytecode_budget_interrupt_ignition_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    bytecode_budget_interrupt(isolate, &raw mut args, CodeKind::INTERPRETED_FUNCTION)
}

pub unsafe fn runtime_bytecode_budget_interrupt_with_stack_check_sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bytecode_budget_interrupt_with_stack_check_sparkplug_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bytecode_budget_interrupt_with_stack_check_sparkplug_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    bytecode_budget_interrupt_with_stack_check(isolate, &raw mut args, CodeKind::BASELINE)
}

pub unsafe fn runtime_bytecode_budget_interrupt_sparkplug(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bytecode_budget_interrupt_sparkplug_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bytecode_budget_interrupt_sparkplug_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    bytecode_budget_interrupt(isolate, &raw mut args, CodeKind::BASELINE)
}

pub unsafe fn runtime_bytecode_budget_interrupt_maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bytecode_budget_interrupt_maglev_impl(args, isolate).base.ptr()
}

#[inline(always)]
// DCHECK_EQ(1, args.length());
pub unsafe fn runtime_bytecode_budget_interrupt_maglev_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    bytecode_budget_interrupt(isolate, &raw mut args, CodeKind::MAGLEV)
}

pub unsafe fn runtime_bytecode_budget_loop_interrupt_maglev(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bytecode_budget_loop_interrupt_maglev_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bytecode_budget_loop_interrupt_maglev_impl(
    mut args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let osr_offset = BytecodeOffset::new(args.smi_value_at(1));
    // Check for stack interrupts here so that we can fold the interrupt check
    // into bytecode budget interrupts.
    let mut check = StackLimitCheck::new(isolate);
    if StackLimitCheck::js_has_overflowed(&raw const check, 0) {
        return Isolate::stack_overflow(isolate);
    } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::NoHeapWrites) {
        let return_value = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::NoHeapWrites);
        if !is_undefined_object(return_value) {
            return return_value;
        }
    }
    if !osr_offset.is_none()
        && Isolate::concurrent_recompilation_enabled(isolate)
        && StackGuard::check_install_code(Isolate::stack_guard(isolate))
    {
        OptimizingCompileDispatcher::install_optimized_functions_if_ready(
            Isolate::optimizing_compile_dispatcher(isolate),
            function,
            optional::from_value_ref(osr_offset),
        );
    }
    bytecode_budget_interrupt(isolate, &raw mut args, CodeKind::MAGLEV)
}

pub unsafe fn runtime_allocate_in_young_generation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_in_young_generation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_in_young_generation_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = args.smi_value_at(0);
    let flags = args.smi_value_at(1);
    check!(is_aligned_i32_i32(size, TAGGED_SIZE), c"IsAligned(size, kTaggedSize)");
    check_gt!(size, 0, c"size > 0");
    // TODO(v8:9472): Until double-aligned allocation is fixed for new-space
    // allocations, don't request it.
    let alignment = AllocationAlignment::TaggedAligned;
    TaggedObject::from_tagged_impl(
        Factory::new_filler_object(
            Isolate::factory(isolate),
            size,
            alignment,
            AllocationType::Young,
            AllocationOrigin::GeneratedCode,
        )
        .deref_heap_object()
        .base,
    )
}

pub unsafe fn runtime_allocate_in_old_generation(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_in_old_generation_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_in_old_generation_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = args.smi_value_at(0);
    let flags = args.smi_value_at(1);
    let alignment = AllocationAlignment::from_raw(flags as u8);
    check!(is_aligned_i32_i32(size, TAGGED_SIZE), c"IsAligned(size, kTaggedSize)");
    check_gt!(size, 0, c"size > 0");
    TaggedObject::from_tagged_impl(
        Factory::new_filler_object(
            Isolate::factory(isolate),
            size,
            alignment,
            AllocationType::Old,
            AllocationOrigin::GeneratedCode,
        )
        .deref_heap_object()
        .base,
    )
}

pub unsafe fn runtime_allocate_in_shared_heap(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_in_shared_heap_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_in_shared_heap_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    // TODO(v8:13070): Align allocations in the builtins that call this.
    let size = args.smi_value_at(0);
    let flags = args.smi_value_at(1);
    let alignment = AllocationAlignment::from_raw(flags as u8);
    check!(is_aligned_i32_i32(size, TAGGED_SIZE), c"IsAligned(size, kTaggedSize)");
    check_gt!(size, 0, c"size > 0");
    let result = Factory::new_filler_object(
        Isolate::factory(isolate),
        size,
        alignment,
        AllocationType::SharedOld,
        AllocationOrigin::GeneratedCode,
    )
    .deref_heap_object();
    rt::dcheck!(is_aligned_usize_i32(
        HeapObject::address(result.arrow()),
        if matches!(alignment, AllocationAlignment::DoubleAligned) { DOUBLE_SIZE } else { TAGGED_SIZE }
    ));
    TaggedObject::from_tagged_impl(result.base)
}

pub unsafe fn runtime_allocate_byte_array(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_byte_array_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_byte_array_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let length = args.positive_smi_value_at(0);
    rt::dcheck!(0 < length);
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::new_byte_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_throw_iterator_error(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_iterator_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_iterator_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(ErrorUtils::new_iterator_error(isolate, object).deref().base.base),
        ptr::null_mut(),
        false,
    )
}

pub unsafe fn runtime_throw_spread_arg_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_spread_arg_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_spread_arg_error_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let message_id_smi = args.smi_value_at(0);
    let message_id = message_template_from_int(message_id_smi);
    let object = DirectHandle::from_handle(args.at::<Object>(1));
    ErrorUtils::throw_spread_arg_error(isolate, message_id, object)
}

pub unsafe fn runtime_throw_called_non_callable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_called_non_callable_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_called_non_callable_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(ErrorUtils::new_called_non_callable_error(isolate, object).deref().base.base),
        ptr::null_mut(),
        false,
    )
}

pub unsafe fn runtime_throw_constructed_non_constructable(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_constructed_non_constructable_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_constructed_non_constructable_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            ErrorUtils::new_constructed_non_constructable(isolate, object).deref().base.base,
        ),
        ptr::null_mut(),
        false,
    )
}

pub unsafe fn runtime_throw_pattern_assignment_non_coercible(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_pattern_assignment_non_coercible_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_pattern_assignment_non_coercible_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    ErrorUtils::throw_load_from_null_or_undefined(isolate, object, MaybeDirectHandle::new())
}

pub unsafe fn runtime_throw_constructor_returned_non_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_constructor_returned_non_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_constructor_returned_non_object_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::DerivedConstructorReturnedNonObject));
}

/// ES6 section 7.3.17 CreateListFromArrayLike (obj)
pub unsafe fn runtime_create_list_from_array_like(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // ES6 section 7.3.17 CreateListFromArrayLike (obj)
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_list_from_array_like_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_list_from_array_like_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    return_result_or_failure!(
        isolate,
        Object::create_list_from_array_like(isolate, object, ElementTypes::All),
        FixedArray
    );
}

pub unsafe fn runtime_increment_use_counter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_increment_use_counter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_increment_use_counter_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let counter = args.smi_value_at(0);
    Isolate::count_usage(isolate, UseCounterFeature::from_raw(counter as u32));
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_and_reset_turbo_profiling_data(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_and_reset_turbo_profiling_data_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_and_reset_turbo_profiling_data_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(args.length(), 2);
    if !BasicBlockProfiler::has_data(BasicBlockProfiler::get(), isolate) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_string_handle_handle(
                MessageTemplate::Invalid,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Runtime Call".as_ptr(),
                    AllocationType::Young
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"V8 was not built with v8_enable_builtins_profiling=true".as_ptr(),
                    AllocationType::Young
                )
            )
        );
    }
    rt::object!(stats_stream = stringstream::construct());
    BasicBlockProfiler::log(
        BasicBlockProfiler::get(),
        isolate,
        (stats_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
    );
    let result: DirectHandle<String> = {
        rt::temp!(t, string);
        DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::c_str_i8({
                stringstream::str(t.p(), stats_stream);
                t.live()
            }),
            AllocationType::Young,
        ))
    };
    BasicBlockProfiler::reset_counts(BasicBlockProfiler::get(), isolate);
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_get_and_reset_runtime_call_stats(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_and_reset_runtime_call_stats_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_and_reset_runtime_call_stats_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(args.length(), 2);
    // RCS has to be enabled with v8_enable_runtime_call_stats = true.
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_string_handle_handle(
            MessageTemplate::Invalid,
            FactoryBase::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"Runtime Call".as_ptr(),
                AllocationType::Young
            ),
            FactoryBase::new_string_from_ascii_checked(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"RCS was disabled at compile-time.".as_ptr(),
                AllocationType::Young
            )
        )
    );
}

pub unsafe fn runtime_ordinary_has_instance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_ordinary_has_instance_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_ordinary_has_instance_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let callable = DirectHandle::from_handle(args.at::<JSAny>(0));
    let object = DirectHandle::from_handle(args.at::<JSAny>(1));
    return_result_or_failure_2!(isolate, Object::ordinary_has_instance(isolate, callable, object));
}

pub unsafe fn runtime_typeof(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_typeof_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_typeof_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    TaggedObject::from_tagged_impl(Object::type_of(isolate, object).deref().base.base)
}

pub unsafe fn runtime_allow_dynamic_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allow_dynamic_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allow_dynamic_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let target = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let global_proxy = DirectHandle::with_object(
        <Tagged<JSObject>>::from_tagged(JSFunction::global_proxy(target.arrow().arrow().arrow())),
        isolate,
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Builtins::AllowDynamicFunction(isolate, target, global_proxy),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_create_async_from_sync_iterator(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_async_from_sync_iterator_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_async_from_sync_iterator_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let sync_iterator_any = DirectHandle::from_handle(args.at::<JSAny>(0));
    let mut sync_iterator = DirectHandle::<JSReceiver>::new();
    if !try_cast_direct_handle_union::<_, _, TaggedObject, CastTraitsJSReceiver>(
        sync_iterator_any,
        &raw mut sync_iterator,
    ) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::SymbolIteratorInvalid));
    }
    let mut next = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut next,
        Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(sync_iterator),
            DirectHandle::from_handle_internalized_string(FactoryBase::next_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    TaggedObject::from_tagged_impl(
        Factory::new_js_async_from_sync_iterator(Isolate::factory(isolate), sync_iterator, next).deref().base.base,
    )
}

pub unsafe fn runtime_get_template_object(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_template_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_template_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let description = DirectHandle::from_handle(args.at::<TemplateObjectDescription>(0));
    let shared_info = DirectHandle::from_handle(args.at::<SharedFunctionInfo>(1));
    let slot_id = args.smi_value_at(2);
    let native_context = DirectHandle::with_object(Context::native_context(Isolate::context(isolate).arrow()), isolate);
    TaggedObject::from_tagged_impl(
        TemplateObjectDescription::get_template_object(isolate, native_context, description, shared_info, slot_id)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_report_message_from_microtask(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_report_message_from_microtask_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_report_message_from_microtask_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Helper to report messages and continue JS execution. This is intended to
    // behave similarly to reporting exceptions which reach the top-level, but
    // allow the JS code to continue.
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    // Valid context is required for reporting an unhandled exception.
    rt::dcheck!(!Isolate::context(isolate).base.is_null());
    let exception = DirectHandle::from_handle(args.at::<Object>(0));
    rt::dcheck!(!Isolate::has_exception(isolate));
    Isolate::set_exception(isolate, exception.deref_object());
    let no_location: *mut MessageLocation = ptr::null_mut();
    let message = Isolate::create_message_or_abort(isolate, exception, no_location);
    MessageHandler::report_message(isolate, no_location, message);
    Isolate::clear_exception(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_get_initializer_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_initializer_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_initializer_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let constructor = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let key = DirectHandle::from_handle(FactoryBase::class_fields_symbol::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    ));
    let initializer = DirectHandle::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        constructor,
        DirectHandle::from_direct_handle_symbol(key),
        AllowAllocation::new(true),
    ));
    initializer.deref_object()
}

pub unsafe fn runtime_double_to_string_with_radix(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_double_to_string_with_radix_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_double_to_string_with_radix_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let number = args.number_value_at(0);
    let mut radix: i32 = 0;
    check!(Object::to_int32_object(args.index(1), &raw mut radix), c"Object::ToInt32(args[1], &radix)");
    rt::local!(chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
    let buffer = array_vector(chars);
    let str_ = double_to_radix_string_view(number, radix, buffer);
    let result = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        str_,
        AllocationType::Young,
    ));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_notify_context_cell_state_will_change(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_notify_context_cell_state_will_change_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_notify_context_cell_state_will_change_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let cell = cast::<ContextCell, HeapObject, _, Handle<ContextCell>>(args.at::<HeapObject>(0));
    DependentCode::deoptimize_dependency_groups_tagged(
        isolate,
        cell.deref(),
        Flags::from_flag(DependentCode::CONTEXT_CELL_CHANGED_GROUP),
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_invalidate_string_wrapper_to_primitive_protector(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_invalidate_string_wrapper_to_primitive_protector_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_invalidate_string_wrapper_to_primitive_protector_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // DCHECK_EQ(0, args.length());
    Protectors::invalidate_string_wrapper_to_primitive(isolate);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_add_lhs_is_string_constant_internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_lhs_is_string_constant_internalize_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_lhs_is_string_constant_internalize_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Lowered to a builtin call instead.
    unreachable!()
}

pub unsafe fn runtime_add_rhs_is_string_constant_internalize(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_rhs_is_string_constant_internalize_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_rhs_is_string_constant_internalize_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Lowered to a builtin call instead.
    unreachable!()
}
