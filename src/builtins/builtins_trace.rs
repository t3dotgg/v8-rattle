// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-trace.cc

use crate::include::v8_platform::{ConvertableToTraceFormat, TracingController_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{make_unique_usize, unique_ptr_JsonTraceValue, unique_ptr_u8_array};
use crate::lib::string::string;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::json::json_stringifier::JsonStringify;
use crate::src::numbers::conversions::DoubleToInt32;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsString;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsNullOrUndefined, IsUndefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{String_, string__utf8_encoding_flag};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{AddTraceEventImpl, SetTraceValue_T, TraceEventHelper, kNoId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeUtf8 {
    /// In the most common cases, the buffer here will be stack allocated.
    /// A heap allocation will only occur if the data is more than MAX_STACK_LENGTH
    /// Given that this is used primarily for trace event categories and names,
    /// the MAX_STACK_LENGTH should be more than enough.
    pub buf_: *mut u8,
    pub data_: [u8; 100],
    pub allocated_: unique_ptr_u8_array,
}

impl rt::Destroy for MaybeUtf8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeUtf8) { MaybeUtf8::dtor(this) }
}

impl MaybeUtf8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_u8_array::__Cr_dtor_1d923(&raw mut (*this).allocated_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<String_>) {
        (*this).buf_ = &raw mut (*this).data_ as *mut u8;
        (*this).allocated_ = unique_ptr_u8_array::__Cr_new_435_2f58f();
        // String::Utf8Length will also flatten the string if necessary.
        let len = String_::Utf8Length(isolate, string).wrapping_add(1);
        Self::AllocateSufficientSpace(this, len);
        let written_length = String_::WriteUtf8(
            isolate,
            string,
            (*this).buf_ as *mut i8,
            len,
            Flags::<i32, i32>::base_new_T_a7beb(string__utf8_encoding_flag::kNullTerminate),
            std::ptr::null_mut::<usize>(),
        );
        let _cmp = CmpEQImpl_usize_usize(written_length, len);
        rt::check!(_cmp, V8_Fatal, c"written_length == len");
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const i8 { (*this).buf_ as *const i8 }

    #[inline]
    pub unsafe fn AllocateSufficientSpace(this: *mut Self, len: usize) {
        if len.wrapping_add(1) > 100 {
            unique_ptr_u8_array::__Cr_op_assign_T_2ad63(
                &raw mut (*this).allocated_,
                &mut rt::scoped(make_unique_usize::<u8>(len.wrapping_add(1))).0,
            );
            (*this).buf_ = (*this).allocated_.get();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonTraceValue {
    pub base: ConvertableToTraceFormat,
    pub data_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonTraceValue_vtable {
    pub destroy: unsafe fn(*mut JsonTraceValue),
    pub delete: unsafe fn(*mut JsonTraceValue),
    pub AppendAsTraceFormat: unsafe fn(*const JsonTraceValue, *mut string),
}

pub static JsonTraceValue_VTABLE: rt::Const<(rt::VTable<JsonTraceValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JsonTraceValue_vtable {
        destroy: JsonTraceValue::dtor,
        delete: |p0| unsafe {
            JsonTraceValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AppendAsTraceFormat: JsonTraceValue::AppendAsTraceFormat,
    },
},));

impl JsonTraceValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JsonTraceValue_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).data_);
        ConvertableToTraceFormat::dtor(this as *mut ConvertableToTraceFormat);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, object: DirectHandle<String_>) {
        *(this as *mut ConvertableToTraceFormat) = ConvertableToTraceFormat::new();
        (*this).base.vptr = &raw const JsonTraceValue_VTABLE.0.0.slots as *const rt::Table;
        string::ctor(&raw mut (*this).data_);
        // object is a JSON string serialized using JSON.stringify() from within
        // the BUILTIN(Trace) method. This may (likely) contain UTF8 values so
        // to grab the appropriate buffer data we have to serialize it out. We
        // hold on to the bits until the AppendAsTraceFormat method is called.
        rt::local!(data, MaybeUtf8);
        MaybeUtf8::ctor(data, isolate, object);
        let _data = rt::guard(data);
        string::op_assign_i8_ptr(&raw mut (*this).data_, MaybeUtf8::op_deref(data));
    }

    #[inline]
    pub unsafe fn AppendAsTraceFormat(this: *const Self, out: *mut string) {
        string::op_add_assign_string_ref(out, &raw const (*this).data_);
    }
}

pub unsafe fn GetCategoryGroupEnabled(isolate: *mut Isolate, string: DirectHandle<String_>) -> *const u8 {
    rt::local!(category, MaybeUtf8);
    MaybeUtf8::ctor(category, isolate, string);
    let _category = rt::guard(category);
    let this_1 = TraceEventHelper::GetTracingController();
    ((**(this_1 as *const *const TracingController_vtable)).GetCategoryGroupEnabled)(
        this_1,
        MaybeUtf8::op_deref(category),
    )
}

/// Builins::kIsTraceCategoryEnabled(category) : bool
pub unsafe fn Builtin_Impl_IsTraceCategoryEnabled(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let category = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    if (*v8_flags.p()).fuzzing.to_bool() {
        // Category handling has many CHECKs we don't want to hit.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    if !IsString(category.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kTraceEventCategoryError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let enabled = *GetCategoryGroupEnabled(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(category, SourceLocation::CurrentIfDebug()),
    ) != 0;
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(enabled).base.base.base)
}

impl CppBuiltin {
    pub unsafe fn IsTraceCategoryEnabled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Builins::kIsTraceCategoryEnabled(category) : bool
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_IsTraceCategoryEnabled(args, isolate).base.ptr()
    }
}

/// Builtin::kTrace(phase, category, name, id, data) : bool
pub unsafe fn Builtin_Impl_Trace(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let phase_arg = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let category = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2));
    let name_arg = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3));
    let id_arg = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4));
    let data_arg = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(
        args.atOrUndefined(isolate, 5),
        SourceLocation::CurrentIfDebug(),
    );
    if (*v8_flags.p()).fuzzing.to_bool() {
        // Category handling has many CHECKs we don't want to hit.
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    if !IsString(category.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kTraceEventCategoryError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let category_group_enabled = GetCategoryGroupEnabled(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(category, SourceLocation::CurrentIfDebug()),
    );
    if *category_group_enabled == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    if !IsNumber(phase_arg.internal_op_deref_const_1a7e3()) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_3), message_template::kTraceEventPhaseError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let phase =
        DoubleToInt32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            phase_arg.internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        ))) as i8;
    if !IsString(name_arg.internal_op_deref_const_1a7e3()) {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_4), message_template::kTraceEventNameError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut flags: u32 = 1 << 0;
    let mut id: i32 = 0;
    if !IsNullOrUndefined(id_arg.internal_op_deref_const_1a7e3()) {
        if !IsNumber(id_arg.internal_op_deref_const_1a7e3()) {
            let isolate_5 = isolate;
            return Isolate::Throw(
                isolate_5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_5), message_template::kTraceEventIDError)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        flags |= 1 << 1;
        id = DoubleToInt32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            id_arg.internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        )));
    }
    let name_str =
        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(name_arg, SourceLocation::CurrentIfDebug());
    if String_::length(name_str.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
        let isolate_6 = isolate;
        return Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_6), message_template::kTraceEventNameLengthError)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(name, MaybeUtf8);
    MaybeUtf8::ctor(name, isolate, name_str);
    let _name = rt::guard(name);
    // We support passing one additional trace event argument with the
    // name "data". Any JSON serializable value may be passed.
    let mut arg_json = DirectHandle::<Object>::new();
    let mut has_arg = false;
    if !IsUndefined(data_arg.internal_op_deref_const_fd519().base) {
        // Serializes the data argument as a JSON string, which is then
        // copied into an object. This eliminates duplicated code but
        // could have perf costs. It is also subject to all the same
        // limitations as JSON.stringify() as it relates to circular
        // references and value limitations (e.g. BigInt is not supported).
        let isolate_7 = isolate;
        if !JsonStringify(
            isolate,
            data_arg,
            Handle::<JSAny>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .internal_To_T_const_289_0bbc7(&raw mut arg_json)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
            );
        }
        if IsString(arg_json.internal_op_deref_const_1a7e3()) {
            has_arg = true;
        }
    }
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    if has_arg {
        let p_1 = rt::operator_new(size_of::<JsonTraceValue>()) as *mut JsonTraceValue;
        JsonTraceValue::ctor(
            p_1,
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(arg_json, SourceLocation::CurrentIfDebug()),
        );
        let mut traced_value = unique_ptr_JsonTraceValue::new_165(p_1);
        let _traced_value = rt::guard(&raw mut traced_value);
        SetTraceValue_T::<JsonTraceValue>(
            unique_ptr_JsonTraceValue::new(&raw mut traced_value),
            &raw mut arg_type,
            &raw mut arg_value,
        );
    }
    let num_args: i32 = if has_arg { 1 } else { 0 };
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        MaybeUtf8::op_deref(name),
        std::ptr::null::<i8>(),
        id as usize,
        kNoId,
        num_args,
        Builtin_Impl_Trace_arg_name.p(),
        &raw const arg_type,
        &raw const arg_value,
        flags,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn Trace(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // Builtin::kTrace(phase, category, name, id, data) : bool
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_Trace(args, isolate).base.ptr()
    }
}

/// We support passing one additional trace event argument with the
/// name "data". Any JSON serializable value may be passed.
pub static Builtin_Impl_Trace_arg_name: rt::Global<*const i8> = rt::Global::new(c"data".as_ptr());
