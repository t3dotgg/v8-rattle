// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/messages.cc, src/execution/messages.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::kMessageListenerTag;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_message::Message;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::array_DirectHandle_Object_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag, ReportStatisticsModeTag};
use crate::src::api::api::{Utils, v8_ToCData_Isolate_ptr_Tagged_Object_25_a85df};
use crate::src::ast::ast::{Assignment, AstNode, Expression, Literal};
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::prettyprinter::{
    CallPrinter, CallPrinter_ErrorHint, call_printer_error_hint, call_printer_spread_error_in_args_hint,
};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::small_vector::SmallVector_FrameSummary_3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    VectorOf_265, base_VectorOf_T_256_72a91, base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    AllocationHint, ShouldThrow, allocation_type, kThrowOnError, new_js_object_type, store_origin,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, CommonFrameWithJSLinkage_vtable, FrameSummaries, FrameSummary,
    FrameSummary_JavaScriptFrameSummary, JavaScriptStackFrameIterator,
};
use crate::src::execution::isolate::{Isolate, Isolate_ExceptionScope, StackLimitCheck};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_Object, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_5390d, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, indirect_handle_String_};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::call_site_info::{CallSiteInfo, SerializeCallSiteInfo_IncrementalStringBuilder_ptr};
use crate::src::objects::casting::{
    TryCast_JSReceiver_Object_DirectHandle, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::debug_objects::{ErrorStackData, StackTraceInfo};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object, kDefaultMode,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::{
    IsErrorStackData, IsFixedArray, IsJSError, IsJSError_Tagged_HeapObject, IsJSFunction,
    IsJSGlobalObject_Tagged_HeapObject, IsJSObject, IsJSReceiver, IsScript, IsString,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::IsPrimitive;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    IsFalse, IsNull, IsNullOrUndefined, IsTheHole, IsTrue, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::DONT_ENUM;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_7edb};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::ParseAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::PrintF;

impl MessageLocation {
    /// Constructors for when source positions are already known.
    /// TODO(delphick): Collapse to a single constructor with a default parameter
    /// when we stop using the GCC that requires this separation.
    pub unsafe fn ctor_Handle_Script_i32_i32(this: *mut Self, script: Handle<Script>, start_pos: i32, end_pos: i32) {
        (*this).script_ = script;
        (*this).start_pos_ = start_pos;
        (*this).end_pos_ = end_pos;
        (*this).bytecode_offset_ = -1;
        (*this).shared_ = Handle::<SharedFunctionInfo>::new();
    }

    pub unsafe fn ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
        this: *mut Self,
        script: Handle<Script>,
        start_pos: i32,
        end_pos: i32,
        shared: Handle<SharedFunctionInfo>,
    ) {
        (*this).script_ = script;
        (*this).start_pos_ = start_pos;
        (*this).end_pos_ = end_pos;
        (*this).bytecode_offset_ = -1;
        (*this).shared_ = shared;
    }

    /// Constructor for when source positions were not collected but which can be
    /// reconstructed from the SharedFunctionInfo and bytecode offset.
    pub unsafe fn ctor_Handle_Script_Handle_SharedFunctionInfo_i32(
        this: *mut Self,
        script: Handle<Script>,
        shared: Handle<SharedFunctionInfo>,
        bytecode_offset: i32,
    ) {
        (*this).script_ = script;
        (*this).start_pos_ = -1;
        (*this).end_pos_ = -1;
        (*this).bytecode_offset_ = bytecode_offset;
        (*this).shared_ = shared;
    }

    pub unsafe fn ctor(this: *mut Self) {
        (*this).script_ = Handle::<Script>::new();
        (*this).start_pos_ = -1;
        (*this).end_pos_ = -1;
        (*this).bytecode_offset_ = -1;
        (*this).shared_ = Handle::<SharedFunctionInfo>::new();
    }
}

impl MessageHandler {
    /// If no message listeners have been registered this one is called
    /// by default.
    pub unsafe fn DefaultMessageReport(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message_obj: DirectHandle<Object>,
    ) {
        let mut str_ = Self::GetLocalizedMessage(isolate, message_obj);
        let _str = rt::guard(&raw mut str_);
        if loc.is_null() {
            PrintF(c"%s\n".as_ptr(), rt::va!(str_.get()));
        } else {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let data = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Script::name(MessageLocation::script(loc).internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let mut data_str = unique_ptr_i8_array::__Cr_new_435_2f58f();
            let _data_str = rt::guard(&raw mut data_str);
            if IsString(data.internal_op_deref_const_1a7e3()) {
                unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                    &raw mut data_str,
                    &mut rt::scoped(String_::ToCString(
                        internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                            data,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                        std::ptr::null_mut::<usize>(),
                    ))
                    .0,
                );
            }
            PrintF(
                c"%s:%i: %s\n".as_ptr(),
                rt::va!(
                    if data_str.__Cr_to_bool_const_66439() {
                        data_str.get() as *const i8
                    } else {
                        c"<unknown>".as_ptr()
                    },
                    MessageLocation::start_pos(loc),
                    str_.get()
                ),
            );
        }
    }

    pub unsafe fn MakeMessageObject(
        isolate: *mut Isolate,
        message: MessageTemplate,
        location: *const MessageLocation,
        argument: DirectHandle<Object>,
        stack_trace: DirectHandle<StackTraceInfo>,
    ) -> Handle<JSMessageObject> {
        let mut start: i32 = -1;
        let mut end: i32 = -1;
        let mut bytecode_offset: i32 = -1;
        let mut script_handle =
            DirectHandle::<Script>::internal_new_T_674_f08ef(Factory::empty_script(Isolate::factory(isolate)));
        let mut shared_info = DirectHandle::<SharedFunctionInfo>::new();
        if !location.is_null() && !(*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            start = MessageLocation::start_pos(location);
            end = MessageLocation::end_pos(location);
            script_handle = DirectHandle::<Script>::internal_new_T_674_f08ef(MessageLocation::script(location));
            bytecode_offset = MessageLocation::bytecode_offset(location);
            shared_info =
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(MessageLocation::shared(location));
        }
        Factory::NewJSMessageObject(
            Isolate::factory(isolate),
            message,
            argument,
            start,
            end,
            shared_info,
            bytecode_offset,
            script_handle,
            stack_trace,
        )
    }

    pub unsafe fn ReportMessage(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message: DirectHandle<JSMessageObject>,
    ) {
        let api_message_obj = Utils::MessageToLocal(DirectHandle::<Object>::new_T_669::<JSMessageObject>(message));
        if Message::ErrorLevel(Local::<Message>::op_arrow(&raw const api_message_obj))
            != crate::include::v8_isolate::Isolate::kMessageError as i32
        {
            Self::ReportMessageNoExceptions(
                isolate,
                loc,
                DirectHandle::<Object>::new_T_669::<JSMessageObject>(message),
                Local::<Value>::new(),
            );
            return;
        }
        // We are calling into embedder's code which can throw exceptions.
        // Thus we need to save current exception state, reset it to the clean one
        // and ignore scheduled exceptions callbacks can throw.

        // We pass the exception object into the message handler callback though.
        let mut exception = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        if Isolate::has_exception(isolate) {
            exception = direct_handle_Object(Isolate::exception(isolate), isolate);
        }
        let _exception_scope = rt::scoped(Isolate_ExceptionScope::new(isolate));
        Isolate::clear_pending_message(isolate);
        // Turn the exception on the message into a string if it is an object.
        if IsJSObject(JSMessageObject::argument(message.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let argument = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                JSMessageObject::argument(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let mut stringified = DirectHandle::<Object>::new();
            // Make sure we don't leak uncaught internally generated Error objects.
            let maybe_stringified: MaybeDirectHandle<Object> = if IsJSError(argument.internal_op_deref_const_1a7e3()) {
                MaybeDirectHandle::<Object>::new_T_259::<String_>(Object::NoSideEffectsToString(isolate, argument))
            } else {
                rt::local!(catcher, TryCatch);
                TryCatch::ctor(catcher, isolate as *mut crate::include::v8_isolate::Isolate);
                let _catcher = rt::guard(catcher);
                TryCatch::SetVerbose(catcher, false);
                TryCatch::SetCaptureMessage(catcher, false);
                MaybeDirectHandle::<Object>::new_T_267::<String_>(Object::ToString_Object_DirectHandle(
                    isolate, argument,
                ))
            };
            if !maybe_stringified.internal_ToHandle_T_const_282_87837(&raw mut stringified) {
                Isolate::clear_pending_message(isolate);
                stringified = DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_exception_string_a5fc8(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            JSMessageObject::set_argument(
                message.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                stringified.internal_op_deref_const_1a7e3(),
                UPDATE_WRITE_BARRIER,
            );
        }
        let api_exception_obj = Utils::ToLocal_DirectHandle_Object(exception);
        Self::ReportMessageNoExceptions(
            isolate,
            loc,
            DirectHandle::<Object>::new_T_669::<JSMessageObject>(message),
            api_exception_obj,
        );
    }

    pub unsafe fn ReportMessageNoExceptions(
        isolate: *mut Isolate,
        loc: *const MessageLocation,
        message: DirectHandle<Object>,
        api_exception_obj: Local<Value>,
    ) {
        let api_message_obj = Utils::MessageToLocal(message);
        let error_level = Message::ErrorLevel(Local::<Message>::op_arrow(&raw const api_message_obj));
        let global_listeners =
            DirectHandle::<ArrayList>::internal_new_T_674_f08ef(Factory::message_listeners(Isolate::factory(isolate)));
        let global_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            global_listeners.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        if global_length == 0 {
            Self::DefaultMessageReport(isolate, loc, message);
        } else {
            for i in 0..global_length {
                let _scope = rt::scoped(HandleScope::new(isolate));
                if IsUndefined(TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    global_listeners.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                )) {
                    continue;
                }
                let listener = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                    TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                        global_listeners.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let callback_obj = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Foreign>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        listener.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        0,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let message_levels = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    listener.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    2,
                ));
                if (message_levels & error_level) == 0 {
                    continue;
                }
                let callback = v8_ToCData_Isolate_ptr_Tagged_Object_25_a85df::<usize, { kMessageListenerTag }>(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(callback_obj.base.base),
                );
                let callback_data = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        listener.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        1,
                    ),
                    isolate,
                );
                {
                    // Do not allow exceptions to propagate.
                    rt::local!(try_catch, TryCatch);
                    TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
                    let _try_catch = rt::guard(try_catch);
                    rt::known(callback)(
                        rt::same_bytes(api_message_obj),
                        rt::same_bytes::<Local<Value>, usize>(
                            if IsUndefined(callback_data.internal_op_deref_const_1a7e3()) {
                                api_exception_obj
                            } else {
                                Utils::ToLocal_DirectHandle_Object(callback_data)
                            },
                        ),
                    );
                }
            }
        }
    }

    pub unsafe fn GetMessage(isolate: *mut Isolate, data: DirectHandle<Object>) -> DirectHandle<String_> {
        let message =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSMessageObject>(data, SourceLocation::CurrentIfDebug());
        let arg = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            JSMessageObject::argument(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        {
            let mut t_1 = rt::room!([DirectHandle<Object>; 1]);
            MessageFormatter::Format(
                isolate,
                JSMessageObject::type_(message.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                if IsTheHole(arg.internal_op_deref_const_1a7e3()) {
                    base_Vector_d161b::<DirectHandle<Object>>::new()
                } else {
                    t_1 = [arg];
                    VectorOf_265::<DirectHandle<Object>>(initializer_list::<DirectHandle<Object>> {
                        __begin_: &raw const t_1 as *const DirectHandle<Object>,
                        __size_: 1,
                    })
                },
            )
        }
    }

    pub unsafe fn GetLocalizedMessage(isolate: *mut Isolate, data: DirectHandle<Object>) -> unique_ptr_i8_array {
        let _scope = rt::scoped(HandleScope::new(isolate));
        String_::ToCString(
            Self::GetMessage(isolate, data).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            std::ptr::null_mut::<usize>(),
        )
    }
}

/// Convert the raw frames as written by Isolate::CaptureSimpleStackTrace into
/// a JSArray of JSCallSite objects.
pub unsafe fn GetStackFrames(
    isolate: *mut Isolate,
    raw_data_for_call_site_infos: DirectHandle<FixedArray>,
) -> MaybeDirectHandle<JSArray> {
    let frame_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        raw_data_for_call_site_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    )) / CallSiteInfo::kCount;
    let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::callsite_function(isolate));
    let sites = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            frame_count,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    for i in 0..frame_count {
        let frame = CallSiteInfo::ConstructFromRawData(isolate, raw_data_for_call_site_infos, i as i32);
        let mut site = DirectHandle::<JSObject>::new();
        if !JSObject::New(
            constructor,
            DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(constructor),
            DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(Handle::<AllocationSite>::null()),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .internal_To_T_const_85_50569(&raw mut site)
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        if JSObject::SetOwnPropertyIgnoreAttributes(
            site,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_call_site_info_symbol_c3964(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<Object>::new_T_669::<CallSiteInfo>(frame),
            DONT_ENUM,
        )
        .IsEmpty()
        {
            return MaybeDirectHandle::<JSArray>::new_NullMaybeType(kNullMaybe);
        }
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            sites.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(site.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }
    MaybeDirectHandle::<JSArray>::new_T_263::<JSArray>(Factory::NewJSArrayWithElements(
        Isolate::factory(isolate),
        DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(sites),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ))
}

pub unsafe fn AppendErrorString(
    isolate: *mut Isolate,
    error: DirectHandle<Object>,
    builder: *mut IncrementalStringBuilder,
) -> MaybeDirectHandle<Object> {
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
    let _try_catch = rt::guard(try_catch);
    TryCatch::SetVerbose(try_catch, false);
    TryCatch::SetCaptureMessage(try_catch, false);
    let mut err_str = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(ErrorUtils::ToString(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, Object>(error, SourceLocation::CurrentIfDebug()),
        error_utils_to_string_message_source::kPreferOriginalMessage,
    ));
    if err_str.is_null() {
        // Error.toString threw. Try to return a string representation of the thrown
        // exception instead.

        if Isolate::is_execution_terminating(isolate) {
            return MaybeDirectHandle::<Object>::new();
        }
        let exception = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
        TryCatch::Reset(try_catch);
        err_str = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(ErrorUtils::ToString(
            isolate,
            exception,
            error_utils_to_string_message_source::kPreferOriginalMessage,
        ));
        if err_str.is_null() {
            // Formatting the thrown exception threw again, give up.
            if Isolate::is_execution_terminating(isolate) {
                return MaybeDirectHandle::<Object>::new();
            }
            IncrementalStringBuilder::AppendCStringLiteral::<8, 8>(builder, c"<error>".as_ptr() as *const [i8; 8]);
        } else {
            // Formatted thrown exception successfully, append it.
            IncrementalStringBuilder::AppendCStringLiteral::<9, 9>(builder, c"<error: ".as_ptr() as *const [i8; 9]);
            IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, err_str.ToHandleChecked());
            IncrementalStringBuilder::AppendCharacter(builder, b'>');
        }
    } else {
        IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, err_str.ToHandleChecked());
    }
    MaybeDirectHandle::<Object>::new_T_259::<Object>(error)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrepareStackTraceScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for PrepareStackTraceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrepareStackTraceScope) { PrepareStackTraceScope::dtor(this) }
}

impl PrepareStackTraceScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate };
        Isolate::set_formatting_stack_trace(this.isolate_, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Isolate::set_formatting_stack_trace((*this).isolate_, false); }
}

impl ErrorUtils {
    /// Formats a textual stack trace from the given structured stack trace.
    /// Note that this can call arbitrary JS code through Error.prepareStackTrace.
    pub unsafe fn FormatStackTrace(
        isolate: *mut Isolate,
        error: DirectHandle<JSObject>,
        raw_stack: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSAny> {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            return MaybeDirectHandle::<JSAny>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let raw_data_for_call_site_infos =
            internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(raw_stack, SourceLocation::CurrentIfDebug());
        let in_recursion = Isolate::formatting_stack_trace(isolate);
        let has_overflowed = StackLimitCheck::new(isolate).HasOverflowed();
        let mut error_context = DirectHandle::<NativeContext>::new();
        if !in_recursion
            && !has_overflowed
            && JSReceiver::GetCreationContext_Isolate_ptr(
                error.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
                isolate,
            )
            .internal_ToHandle_T_const_282_87837(&raw mut error_context)
        {
            if Isolate::HasPrepareStackTraceCallback(isolate) {
                let _scope = rt::scoped(PrepareStackTraceScope::new(isolate));
                let mut sites = DirectHandle::<JSArray>::new();
                if !GetStackFrames(isolate, raw_data_for_call_site_infos).internal_To_T_const_289_0bbc7(&raw mut sites)
                {
                    return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
                }
                let mut result = DirectHandle::<Object>::new();
                if !Isolate::RunPrepareStackTraceCallback(isolate, error_context, error, sites)
                    .internal_To_T_const_289_0bbc7(&raw mut result)
                {
                    return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
                }
                return MaybeDirectHandle::<JSAny>::new_T_259::<JSAny>(internal_Cast_T_SourceLocation_520_cef79::<
                    Object,
                    JSAny,
                >(
                    result, SourceLocation::CurrentIfDebug()
                ));
            } else {
                let global_error = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                    Context::error_function(
                        error_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                    ),
                    isolate,
                );
                // If there's a user-specified "prepareStackTrace" function, call it on
                // the frames and use its result.

                let mut prepare_stack_trace = DirectHandle::<Object>::new();
                if !JSReceiver::GetProperty(
                    isolate,
                    DirectHandle::<JSReceiver>::new_T_669::<JSFunction>(global_error),
                    c"prepareStackTrace".as_ptr(),
                )
                .internal_To_T_const_85_50569(&raw mut prepare_stack_trace)
                {
                    return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
                }
                if IsJSFunction(prepare_stack_trace.internal_op_deref_const_1a7e3()) {
                    let _scope_2 = rt::scoped(PrepareStackTraceScope::new(isolate));
                    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kErrorPrepareStackTrace);
                    let mut sites = DirectHandle::<JSArray>::new();
                    if !GetStackFrames(isolate, raw_data_for_call_site_infos)
                        .internal_To_T_const_289_0bbc7(&raw mut sites)
                    {
                        return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
                    }
                    let mut args = array_DirectHandle_Object_2::__Cr_new_8ec92();
                    if IsJSGlobalObject_Tagged_HeapObject(error.internal_op_deref_const_6bcd5().base) {
                        // Pass global proxy instead of global object.
                        *array_DirectHandle_Object_2::op_index(&raw mut args, 0) =
                            DirectHandle::<Object>::new_T_669::<JSGlobalProxy>(
                                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSGlobalProxy>(
                                    JSGlobalObject::global_proxy(
                                        internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                                            error.internal_op_deref_const_6bcd5(),
                                            SourceLocation::CurrentIfDebug(),
                                        )
                                        .op_arrow(),
                                    ),
                                    isolate,
                                ),
                            );
                    } else {
                        *array_DirectHandle_Object_2::op_index(&raw mut args, 0) =
                            DirectHandle::<Object>::new_T_669::<JSObject>(error);
                    }
                    *array_DirectHandle_Object_2::op_index(&raw mut args, 1) =
                        DirectHandle::<Object>::new_T_669::<JSArray>(sites);
                    let mut result = DirectHandle::<Object>::new();
                    if !Execution::Call(
                        isolate,
                        prepare_stack_trace,
                        DirectHandle::<Object>::new_T_669::<JSFunction>(global_error),
                        base_VectorOf_T_256_72a91::<2>(&raw mut args)
                            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                    )
                    .internal_To_T_const_85_50569(&raw mut result)
                    {
                        return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
                    }
                    return MaybeDirectHandle::<JSAny>::new_T_259::<JSAny>(internal_Cast_T_SourceLocation_520_cef79::<
                        Object,
                        JSAny,
                    >(
                        result, SourceLocation::CurrentIfDebug()
                    ));
                }
            }
        }
        // Otherwise, run our internal formatting logic.
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        if AppendErrorString(isolate, DirectHandle::<Object>::new_T_669::<JSObject>(error), builder).IsEmpty() {
            return MaybeDirectHandle::<JSAny>::new_NullMaybeType(kNullMaybe);
        }
        let elems_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            raw_data_for_call_site_infos.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        )) / CallSiteInfo::kCount;
        for i in 0..elems_len {
            IncrementalStringBuilder::AppendCStringLiteral::<9, 9>(builder, c"\n    at ".as_ptr() as *const [i8; 9]);
            let frame = CallSiteInfo::ConstructFromRawData(isolate, raw_data_for_call_site_infos, i as i32);
            // TODO(marja): Avoid CallSiteInfo creation since we serialize it right
            // away.
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
            let _try_catch = rt::guard(try_catch);
            SerializeCallSiteInfo_IncrementalStringBuilder_ptr(isolate, frame, builder);
            if Isolate::has_exception(isolate) {
                // CallSite.toString threw. Parts of the current frame might have been
                // stringified already regardless. Still, try to append a string
                // representation of the thrown exception.

                let exception =
                    DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Isolate::exception(isolate), isolate);
                TryCatch::Reset(try_catch);
                let exception_string = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Self::ToString(
                    isolate,
                    exception,
                    error_utils_to_string_message_source::kCurrentMessageProperty,
                ));
                if exception_string.is_null() {
                    // Formatting the thrown exception threw again, give up.

                    IncrementalStringBuilder::AppendCStringLiteral::<8, 8>(
                        builder,
                        c"<error>".as_ptr() as *const [i8; 8],
                    );
                } else {
                    // Formatted thrown exception successfully, append it.
                    IncrementalStringBuilder::AppendCStringLiteral::<9, 9>(
                        builder,
                        c"<error: ".as_ptr() as *const [i8; 9],
                    );
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(
                        builder,
                        exception_string.ToHandleChecked(),
                    );
                    IncrementalStringBuilder::AppendCStringLiteral::<8, 8>(
                        builder,
                        c"<error>".as_ptr() as *const [i8; 8],
                    );
                }
            }
        }
        MaybeDirectHandle::<JSAny>::new_T_267::<String_>(IncrementalStringBuilder::Finish(builder, kThrowOnError))
    }
}

impl MessageFormatter {
    pub unsafe fn Format(
        isolate: *mut Isolate,
        index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> DirectHandle<String_> {
        let mut arg_strings = rt::room!([DirectHandle<String_>; 3]);
        rt::construct_array(
            &raw mut arg_strings as *mut DirectHandle<String_>,
            rt::len(&raw const arg_strings),
            |e_1| *e_1 = DirectHandle::<String_>::new(),
        );
        for i in 0..args.size() {
            *(&raw mut arg_strings as *mut DirectHandle<String_>).add(i) =
                Object::NoSideEffectsToString(isolate, *args.op_index(i));
        }
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        TryCatch::SetVerbose(try_catch, false);
        TryCatch::SetCaptureMessage(try_catch, false);
        let maybe_result_string = Self::TryFormat(
            isolate,
            index,
            base_VectorOf_T_usize_249_a1b3f::<DirectHandle<String_>>(
                &raw mut arg_strings as *mut DirectHandle<String_>,
                args.size(),
            )
            .to_Vector_const_DirectHandle_String__DirectHandle_String_(),
        );
        let mut result_string = Handle::<String_>::new();
        if !maybe_result_string.internal_ToHandle_T_const_64_1503d(&raw mut result_string) {
            return DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"<error>".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        // A string that has been obtained from JS code in this way is
        // likely to be a complicated ConsString of some sort.  We flatten it
        // here to improve the efficiency of converting it to a C string and
        // other operations that are likely to take place (see GetLocalizedMessage
        // for example).
        DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
            isolate,
            result_string,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn TemplateString(index: MessageTemplate) -> *const i8 {
        match index {
            message_template::kNone => return rt::EMPTY.as_ptr(),
            message_template::kConflictingPrivateName => return c"Operation is ambiguous because there are more than one private name'%' on the object".as_ptr(),
            message_template::kCyclicProto => return c"Cyclic __proto__ value".as_ptr(),
            message_template::kDebugger => return c"Debugger: %".as_ptr(),
            message_template::kDebuggerLoading => return c"Error loading debugger".as_ptr(),
            message_template::kDefaultOptionsMissing => return c"Internal % error. Default options are missing.".as_ptr(),
            message_template::kDeletePrivateField => return c"Private fields can not be deleted".as_ptr(),
            message_template::kPlaceholderOnly => return c"%".as_ptr(),
            message_template::kUncaughtException => return c"Uncaught %".as_ptr(),
            message_template::kUnsupported => return c"Not supported".as_ptr(),
            message_template::kWrongServiceType => return c"Internal error, wrong service type: %".as_ptr(),
            message_template::kWrongValueType => return c"Internal error. Wrong value type.".as_ptr(),
            message_template::kIcuError => return c"Internal error. Icu error.".as_ptr(),
            message_template::kTargetNonFunction => return c"% was called on %, which is % and not a function".as_ptr(),
            message_template::kArgumentsDisallowedInInitializerAndStaticBlock => return c"'arguments' is not allowed in class field initializer or static initialization block".as_ptr(),
            message_template::kArgumentIsNonObject => return c"% argument must be an object".as_ptr(),
            message_template::kArgumentIsNonString => return c"% argument must be a string".as_ptr(),
            message_template::kArrayBufferDetachKeyDoesntMatch => return c"Provided key doesn't match [[ArrayBufferDetachKey]]".as_ptr(),
            message_template::kArrayBufferTooShort => return c"Derived ArrayBuffer constructor created a buffer which was too small".as_ptr(),
            message_template::kArrayBufferSpeciesThis => return c"ArrayBuffer subclass returned this from species constructor".as_ptr(),
            message_template::kAwaitNotInAsyncContext => return c"await is only valid in async functions and the top level bodies of modules".as_ptr(),
            message_template::kAwaitNotInDebugEvaluate => return c"await can not be used when evaluating code while paused in the debugger".as_ptr(),
            message_template::kAtomicsOperationNotAllowed => return c"% cannot be called in this context".as_ptr(),
            message_template::kBadRoundingType => return c"RoundingType is not fractionDigits".as_ptr(),
            message_template::kBadSortComparisonFunction => return c"The comparison function must be either a function or undefined: %".as_ptr(),
            message_template::kBigIntFromNumber => return c"The number % cannot be converted to a BigInt because it is not an integer".as_ptr(),
            message_template::kBigIntFromObject => return c"Cannot convert % to a BigInt".as_ptr(),
            message_template::kBigIntMixedTypes => return c"Cannot mix BigInt and other types, use explicit conversions".as_ptr(),
            message_template::kBigIntSerializeJSON => return c"Do not know how to serialize a BigInt".as_ptr(),
            message_template::kBigIntShr => return c"BigInts have no unsigned right shift, use >> instead".as_ptr(),
            message_template::kBigIntToNumber => return c"Cannot convert a BigInt value to a number".as_ptr(),
            message_template::kCalledNonCallable => return c"% is not a function".as_ptr(),
            message_template::kCalledOnNonObject => return c"% called on non-object".as_ptr(),
            message_template::kCalledOnNullOrUndefined => return c"% called on null or undefined".as_ptr(),
            message_template::kCallShadowRealmEvaluateThrew => return c"ShadowRealm evaluate threw (%)".as_ptr(),
            message_template::kCallSiteExpectsFunction => return c"CallSite expects wasm object as first or function as second argument, got <%, %>".as_ptr(),
            message_template::kCallSiteMethod => return c"CallSite method % expects CallSite as receiver".as_ptr(),
            message_template::kCallSiteMethodCrossedShadowRealmBoundary => return c"CallSite method % cannot access objects across ShadowRealm boundary".as_ptr(),
            message_template::kCallWrappedFunctionThrew => return c"WrappedFunction threw (%)".as_ptr(),
            message_template::kCannotBeShared => return c"% cannot be shared".as_ptr(),
            message_template::kCannotConvertToPrimitive => return c"Cannot convert object to primitive value".as_ptr(),
            message_template::kCannotPreventExt => return c"Cannot prevent extensions".as_ptr(),
            message_template::kCannotFreeze => return c"Cannot freeze".as_ptr(),
            message_template::kCannotFreezeArrayBufferView => return c"Cannot freeze array buffer views with elements".as_ptr(),
            message_template::kCannotSeal => return c"Cannot seal".as_ptr(),
            message_template::kCannotSealArrayBufferView => return c"Cannot seal array buffer views with elements".as_ptr(),
            message_template::kCannotWrap => return c"Cannot wrap target callable (%)".as_ptr(),
            message_template::kCircularStructure => return c"Converting circular structure to JSON%".as_ptr(),
            message_template::kConstructAbstractClass => return c"Abstract class % not directly constructable".as_ptr(),
            message_template::kConstAssign => return c"Assignment to constant variable.".as_ptr(),
            message_template::kConstructorClassField => return c"Classes may not have a field named 'constructor'".as_ptr(),
            message_template::kConstructorNonCallable => return c"Class constructor % cannot be invoked without 'new'".as_ptr(),
            message_template::kAnonymousConstructorNonCallable => return c"Class constructors cannot be invoked without 'new'".as_ptr(),
            message_template::kConstructorNotFunction => return c"Constructor % requires 'new'".as_ptr(),
            message_template::kConstructorNotReceiver => return c"The .constructor property is not an object".as_ptr(),
            message_template::kCurrencyCode => return c"Currency code is required with currency style.".as_ptr(),
            message_template::kCyclicModuleDependency => return c"Detected cycle while resolving name '%' in '%'".as_ptr(),
            message_template::kDataViewNotArrayBuffer => return c"First argument to DataView constructor must be an ArrayBuffer".as_ptr(),
            message_template::kDateType => return c"this is not a Date object.".as_ptr(),
            message_template::kDebuggerFrame => return c"Debugger: Invalid frame index.".as_ptr(),
            message_template::kDebuggerType => return c"Debugger: Parameters have wrong types.".as_ptr(),
            message_template::kDeclarationMissingInitializer => return c"Missing initializer in % declaration".as_ptr(),
            message_template::kDefineDisallowed => return c"Cannot define property %, object is not extensible".as_ptr(),
            message_template::kTypedArrayDetachedErrorOperation => return c"Cannot perform % on a detached ArrayBuffer".as_ptr(),
            message_template::kTypedArrayOOBErrorOperation => return c"Cannot perform % out-of-bounds of the ArrayBuffer".as_ptr(),
            message_template::kTypedArrayValidateErrorOperation => return c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".as_ptr(),
            message_template::kTypedArrayValidateWriteErrorOperation => return if (*v8_flags.p()).js_immutable_arraybuffer.to_bool() { c"Cannot perform % on a detached or out-of-bounds or immutable ArrayBuffer".as_ptr() } else { c"Cannot perform % on a detached or out-of-bounds ArrayBuffer".as_ptr() },
            message_template::kTypedArrayImmutableBufferErrorOperation => return c"Cannot perform % on an immutable ArrayBuffer".as_ptr(),
            message_template::kDoNotUse => return c"Do not use %; %".as_ptr(),
            message_template::kDuplicateTemplateProperty => return c"Object template has duplicate property '%'".as_ptr(),
            message_template::kExtendsValueNotConstructor => return c"Class extends value % is not a constructor or null".as_ptr(),
            message_template::kFirstArgumentNotRegExp => return c"First argument to % must not be a regular expression".as_ptr(),
            message_template::kFunctionBind => return c"Bind must be called on a function".as_ptr(),
            message_template::kGeneratorRunning => return c"Generator is already running".as_ptr(),
            message_template::kIllegalInvocation => return c"Illegal invocation".as_ptr(),
            message_template::kImmutablePrototypeSet => return c"Immutable prototype object '%' cannot have their prototype set".as_ptr(),
            message_template::kImportAttributesDuplicateKey => return c"Import attribute has duplicate key '%'".as_ptr(),
            message_template::kImportCallNotNewExpression => return c"Cannot use new with import".as_ptr(),
            message_template::kImportOutsideModule => return c"Cannot use import statement outside a module".as_ptr(),
            message_template::kImportMetaOutsideModule => return c"Cannot use 'import.meta' outside a module".as_ptr(),
            message_template::kImportMissingSpecifier => return c"import() requires a specifier".as_ptr(),
            message_template::kImportShadowRealmRejected => return c"Cannot import in ShadowRealm (%)".as_ptr(),
            message_template::kIncompatibleMethodReceiver => return c"Method % called on incompatible receiver %".as_ptr(),
            message_template::kInstanceofNonobjectProto => return c"Function has non-object prototype '%' in instanceof check".as_ptr(),
            message_template::kInvalidArgument => return c"invalid_argument".as_ptr(),
            message_template::kInvalidArgumentForTemporal => return c"Invalid argument for Temporal %".as_ptr(),
            message_template::kInvalidOption => return c"invalid option %".as_ptr(),
            message_template::kInvalidInOperatorUse => return c"Cannot use 'in' operator to search for '%' in %".as_ptr(),
            message_template::kInvalidRawJsonValue => return c"Invalid value for JSON.rawJSON".as_ptr(),
            message_template::kInvalidRegExpExecResult => return c"RegExp exec method returned something other than an Object or null".as_ptr(),
            message_template::kInvalidUnit => return c"Invalid unit argument for %() '%'".as_ptr(),
            message_template::kIsNotNumber => return c"Type of '%' must be 'number', found '%'".as_ptr(),
            message_template::kIterableYieldedNonString => return c"Iterable yielded % which is not a string".as_ptr(),
            message_template::kIteratorReduceNoInitial => return c"Reduce of a done iterator with no initial value".as_ptr(),
            message_template::kIteratorResultNotAnObject => return c"Iterator result % is not an object".as_ptr(),
            message_template::kInvalidIteratorZipMode => return c"% mode must be 'shortest', 'longest', or 'strict'".as_ptr(),
            message_template::kIteratorZipStrictMismatch => return c"Iterators passed to % in 'strict' mode must have the same length".as_ptr(),
            message_template::kSpreadIteratorSymbolNonCallable => return c"Spread syntax requires ...iterable[Symbol.iterator] to be a function".as_ptr(),
            message_template::kFirstArgumentIteratorSymbolNonCallable => return c"% requires that the property of the first argument, items[Symbol.iterator], when exists, be a function".as_ptr(),
            message_template::kFirstArgumentAsyncIteratorSymbolNonCallable => return c"% requires that the property of the first argument, items[Symbol.asyncIterator], when exists, be a function".as_ptr(),
            message_template::kIteratorValueNotAnObject => return c"Iterator value % is not an entry object".as_ptr(),
            message_template::kKeysMethodInvalid => return c"Result of the keys method is not an object".as_ptr(),
            message_template::kLanguageID => return c"Language ID should be string or object.".as_ptr(),
            message_template::kLocaleNotEmpty => return c"First argument to Intl.Locale constructor can't be empty or missing".as_ptr(),
            message_template::kLocaleBadParameters => return c"Incorrect locale information provided".as_ptr(),
            message_template::kListFormatBadParameters => return c"Incorrect ListFormat information provided".as_ptr(),
            message_template::kMapperFunctionNonCallable => return c"flatMap mapper function is not callable".as_ptr(),
            message_template::kMethodInvokedOnWrongType => return c"Method invoked on an object that is not %.".as_ptr(),
            message_template::kNoAccess => return c"no access".as_ptr(),
            message_template::kNonCallableInInstanceOfCheck => return c"Right-hand side of 'instanceof' is not callable".as_ptr(),
            message_template::kNonCoercible => return c"Cannot destructure '%' as it is %.".as_ptr(),
            message_template::kNonCoercibleWithProperty => return c"Cannot destructure property '%' of '%' as it is %.".as_ptr(),
            message_template::kNonExtensibleProto => return c"% is not extensible".as_ptr(),
            message_template::kNonObjectAttributesOption => return c"The 'with' option must be an object".as_ptr(),
            message_template::kNonObjectInInstanceOfCheck => return c"Right-hand side of 'instanceof' is not an object".as_ptr(),
            message_template::kNonObjectPrivateNameAccess => return c"Cannot access private name % from %".as_ptr(),
            message_template::kNonObjectPropertyLoad => return c"Cannot read properties of %".as_ptr(),
            message_template::kNonObjectPropertyLoadWithProperty => return c"Cannot read properties of % (reading '%')".as_ptr(),
            message_template::kNonObjectPropertyStore => return c"Cannot set properties of %".as_ptr(),
            message_template::kNonObjectPropertyStoreWithProperty => return c"Cannot set properties of % (setting '%')".as_ptr(),
            message_template::kNonObjectImportArgument => return c"The second argument to import() must be an object".as_ptr(),
            message_template::kNonStringImportAttributeValue => return c"Import attribute value must be a string".as_ptr(),
            message_template::kNoSetterInCallback => return c"Cannot set property % of % which has only a getter".as_ptr(),
            message_template::kNotAnIterator => return c"% is not an iterator".as_ptr(),
            message_template::kNotReadyForSyncExec => return c"Deferred module is not ready for sync execution".as_ptr(),
            message_template::kPromiseNewTargetUndefined => return c"Promise constructor cannot be invoked without 'new'".as_ptr(),
            message_template::kNotConstructor => return c"% is not a constructor".as_ptr(),
            message_template::kNotDateObject => return c"this is not a Date object.".as_ptr(),
            message_template::kNotGeneric => return c"% requires that 'this' be a %".as_ptr(),
            message_template::kNotCallable => return c"% is not a function".as_ptr(),
            message_template::kNotCallableOrIterable => return c"% is not a function or its return value is not iterable".as_ptr(),
            message_template::kNotCallableOrAsyncIterable => return c"% is not a function or its return value is not async iterable".as_ptr(),
            message_template::kNotFiniteNumber => return c"Value need to be finite number for %()".as_ptr(),
            message_template::kNotIterable => return c"% is not iterable".as_ptr(),
            message_template::kNotIterableNoSymbolLoad => return c"% is not iterable (cannot read property %)".as_ptr(),
            message_template::kNotAsyncIterable => return c"% is not async iterable".as_ptr(),
            message_template::kNotPropertyName => return c"% is not a valid property name".as_ptr(),
            message_template::kNotTypedArray => return c"this is not a typed array.".as_ptr(),
            message_template::kNotSuperConstructor => return c"Super constructor % of % is not a constructor".as_ptr(),
            message_template::kNotSuperConstructorAnonymousClass => return c"Super constructor % of anonymous class is not a constructor".as_ptr(),
            message_template::kNotIntegerTypedArray => return c"% is not an integer typed array.".as_ptr(),
            message_template::kNotInt32OrBigInt64TypedArray => return c"% is not an int32 or BigInt64 typed array.".as_ptr(),
            message_template::kNotSharedTypedArray => return c"% is not a shared typed array.".as_ptr(),
            message_template::kObjectGetterExpectingFunction => return c"Object.prototype.__defineGetter__: Expecting function".as_ptr(),
            message_template::kObjectGetterCallable => return c"Getter must be a function: %".as_ptr(),
            message_template::kObjectNotExtensible => return c"Cannot add property %, object is not extensible".as_ptr(),
            message_template::kObjectSetterExpectingFunction => return c"Object.prototype.__defineSetter__: Expecting function".as_ptr(),
            message_template::kObjectSetterCallable => return c"Setter must be a function: %".as_ptr(),
            message_template::kOrdinaryFunctionCalledAsConstructor => return c"Function object that's not a constructor was created with new".as_ptr(),
            message_template::kPromiseCyclic => return c"Chaining cycle detected for promise %".as_ptr(),
            message_template::kPromiseExecutorAlreadyInvoked => return c"Promise executor has already been invoked with non-undefined arguments".as_ptr(),
            message_template::kPromiseNonCallable => return c"Promise resolve or reject function is not callable".as_ptr(),
            message_template::kPropertyDescObject => return c"Property description must be an object: %".as_ptr(),
            message_template::kPropertyNotFunction => return c"'%' returned for property '%' of object '%' is not a function".as_ptr(),
            message_template::kProtoObjectOrNull => return c"Object prototype may only be an Object or null: %".as_ptr(),
            message_template::kPrototypeParentNotAnObject => return c"Class extends value does not have valid prototype property %".as_ptr(),
            message_template::kProxyConstructNonObject => return c"'construct' on proxy: trap returned non-object ('%')".as_ptr(),
            message_template::kProxyDefinePropertyNonConfigurable => return c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which is either non-existent or configurable in the proxy target".as_ptr(),
            message_template::kProxyDefinePropertyNonConfigurableWritable => return c"'defineProperty' on proxy: trap returned truish for defining non-configurable property '%' which cannot be non-writable, unless there exists a corresponding non-configurable, non-writable own property of the target object.".as_ptr(),
            message_template::kProxyDefinePropertyNonExtensible => return c"'defineProperty' on proxy: trap returned truish for adding property '%'  to the non-extensible proxy target".as_ptr(),
            message_template::kProxyDefinePropertyIncompatible => return c"'defineProperty' on proxy: trap returned truish for adding property '%'  that is incompatible with the existing property in the proxy target".as_ptr(),
            message_template::kProxyDeletePropertyNonConfigurable => return c"'deleteProperty' on proxy: trap returned truish for property '%' which is non-configurable in the proxy target".as_ptr(),
            message_template::kProxyDeletePropertyNonExtensible => return c"'deleteProperty' on proxy: trap returned truish for property '%' but the proxy target is non-extensible".as_ptr(),
            message_template::kProxyGetNonConfigurableData => return c"'get' on proxy: property '%' is a read-only and non-configurable data property on the proxy target but the proxy did not return its actual value (expected '%' but got '%')".as_ptr(),
            message_template::kProxyGetNonConfigurableAccessor => return c"'get' on proxy: property '%' is a non-configurable accessor property on the proxy target and does not have a getter function, but the trap did not return 'undefined' (got '%')".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorIncompatible => return c"'getOwnPropertyDescriptor' on proxy: trap returned descriptor for property '%' that is incompatible with the existing property in the proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorInvalid => return c"'getOwnPropertyDescriptor' on proxy: trap returned neither object nor undefined for property '%'".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorNonConfigurable => return c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurability for property '%' which is either non-existent or configurable in the proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorNonConfigurableWritable => return c"'getOwnPropertyDescriptor' on proxy: trap reported non-configurable and non-writable for property '%' which is non-configurable, writable in the proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorNonExtensible => return c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which exists in the non-extensible proxy target".as_ptr(),
            message_template::kProxyGetOwnPropertyDescriptorUndefined => return c"'getOwnPropertyDescriptor' on proxy: trap returned undefined for property '%' which is non-configurable in the proxy target".as_ptr(),
            message_template::kProxyGetPrototypeOfInvalid => return c"'getPrototypeOf' on proxy: trap returned neither object nor null".as_ptr(),
            message_template::kProxyGetPrototypeOfNonExtensible => return c"'getPrototypeOf' on proxy: proxy target is non-extensible but the trap did not return its actual prototype".as_ptr(),
            message_template::kProxyHasNonConfigurable => return c"'has' on proxy: trap returned falsish for property '%' which exists in the proxy target as non-configurable".as_ptr(),
            message_template::kProxyHasNonExtensible => return c"'has' on proxy: trap returned falsish for property '%' but the proxy target is not extensible".as_ptr(),
            message_template::kProxyIsExtensibleInconsistent => return c"'isExtensible' on proxy: trap result does not reflect extensibility of proxy target (which is '%')".as_ptr(),
            message_template::kProxyNonObject => return c"Cannot create proxy with a non-object as target or handler".as_ptr(),
            message_template::kProxyOwnKeysMissing => return c"'ownKeys' on proxy: trap result did not include '%'".as_ptr(),
            message_template::kProxyOwnKeysNonExtensible => return c"'ownKeys' on proxy: trap returned extra keys but proxy target is non-extensible".as_ptr(),
            message_template::kProxyOwnKeysDuplicateEntries => return c"'ownKeys' on proxy: trap returned duplicate entries".as_ptr(),
            message_template::kProxyPreventExtensionsExtensible => return c"'preventExtensions' on proxy: trap returned truish but the proxy target is extensible".as_ptr(),
            message_template::kProxyPrivate => return c"Cannot pass private property name to proxy trap".as_ptr(),
            message_template::kProxyRevoked => return c"Cannot perform '%' on a proxy that has been revoked".as_ptr(),
            message_template::kProxySetFrozenData => return c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable data property with a different value".as_ptr(),
            message_template::kProxySetFrozenAccessor => return c"'set' on proxy: trap returned truish for property '%' which exists in the proxy target as a non-configurable and non-writable accessor property without a setter".as_ptr(),
            message_template::kProxySetPrototypeOfNonExtensible => return c"'setPrototypeOf' on proxy: trap returned truish for setting a new prototype on the non-extensible proxy target".as_ptr(),
            message_template::kProxyTrapReturnedFalsish => return c"'%' on proxy: trap returned falsish".as_ptr(),
            message_template::kProxyTrapReturnedFalsishFor => return c"'%' on proxy: trap returned falsish for property '%'".as_ptr(),
            message_template::kRedefineDisallowed => return c"Cannot redefine property: %".as_ptr(),
            message_template::kRedefineExternalArray => return c"Cannot redefine a property of an object with external array elements".as_ptr(),
            message_template::kReduceNoInitial => return c"Reduce of empty array with no initial value".as_ptr(),
            message_template::kRegExpFlags => return c"Cannot supply flags when constructing one RegExp from another".as_ptr(),
            message_template::kRegExpNonObject => return c"% getter called on non-object %".as_ptr(),
            message_template::kRegExpNonRegExp => return c"% getter called on non-RegExp object".as_ptr(),
            message_template::kRegExpGlobalInvokedOnNonGlobal => return c"% called with a non-global RegExp argument".as_ptr(),
            message_template::kRelativeDateTimeFormatterBadParameters => return c"Incorrect RelativeDateTimeFormatter provided".as_ptr(),
            message_template::kResolverNotAFunction => return c"Promise resolver % is not a function".as_ptr(),
            message_template::kReturnMethodNotCallable => return c"The iterator's 'return' method is not callable".as_ptr(),
            message_template::kSizeIsNaN => return c"The .size property is NaN".as_ptr(),
            message_template::kShadowRealmErrorStackNonString => return c"Error stack is not a string in ShadowRealm (%)".as_ptr(),
            message_template::kShadowRealmErrorStackThrows => return c"Error stack getter threw in ShadowRealm (%)".as_ptr(),
            message_template::kSharedArrayBufferTooShort => return c"Derived SharedArrayBuffer constructor created a buffer which was too small".as_ptr(),
            message_template::kSharedArrayBufferSpeciesThis => return c"SharedArrayBuffer subclass returned this from species constructor".as_ptr(),
            message_template::kStaticPrototype => return c"Classes may not have a static property named 'prototype'".as_ptr(),
            message_template::kStrictCannotCreateProperty => return c"Cannot create property '%' on % '%'".as_ptr(),
            message_template::kStrictCannotDeleteProperty => return c"Cannot delete property '%' of %".as_ptr(),
            message_template::kStrictCannotSetProperty => return c"Cannot assign to property '%' of %".as_ptr(),
            message_template::kStrictPoisonPill => return c"'caller', 'callee', and 'arguments' properties may not be accessed on strict mode functions or the arguments objects for calls to them".as_ptr(),
            message_template::kStrictReadOnlyProperty => return c"Cannot assign to read only property '%' of % '%'".as_ptr(),
            message_template::kStringMatchAllNullOrUndefinedFlags => return c"The .flags property of the argument to String.prototype.matchAll cannot be null or undefined".as_ptr(),
            message_template::kSymbolIteratorInvalid => return c"Result of the Symbol.iterator method is not an object".as_ptr(),
            message_template::kSymbolAsyncIteratorInvalid => return c"Result of the Symbol.asyncIterator method is not an object".as_ptr(),
            message_template::kSymbolKeyFor => return c"% is not a symbol".as_ptr(),
            message_template::kSymbolToNumber => return c"Cannot convert a Symbol value to a number".as_ptr(),
            message_template::kSymbolToString => return c"Cannot convert a Symbol value to a string".as_ptr(),
            message_template::kTemporal => return c"Temporal error: %".as_ptr(),
            message_template::kTemporalWithArg => return c"Temporal error: % %.".as_ptr(),
            message_template::kThrowMethodMissing => return c"The iterator does not provide a 'throw' method.".as_ptr(),
            message_template::kTopLevelAwaitStalled => return c"Top-level await promise never resolved".as_ptr(),
            message_template::kUndefinedOrNullToObject => return c"Cannot convert undefined or null to object".as_ptr(),
            message_template::kAwaitUsingAssign => return c"Assignment to await using variable.".as_ptr(),
            message_template::kUsingAssign => return c"Assignment to using variable.".as_ptr(),
            message_template::kValueAndAccessor => return c"Invalid property descriptor. Cannot both specify accessors and a value or writable attribute, %".as_ptr(),
            message_template::kVarRedeclaration => return c"Identifier '%' has already been declared".as_ptr(),
            message_template::kVarNotAllowedInEvalScope => return c"Identifier '%' cannot be declared with 'var' in current evaluation scope, consider trying 'let' instead".as_ptr(),
            message_template::kWrongArgs => return c"%: Arguments list has wrong type".as_ptr(),
            message_template::kNotDefined => return c"% is not defined".as_ptr(),
            message_template::kSuperAlreadyCalled => return c"Super constructor may only be called once".as_ptr(),
            message_template::kAccessedUninitializedVariable => return c"Cannot access '%' before initialization".as_ptr(),
            message_template::kUnsupportedSuper => return c"Unsupported reference to 'super'".as_ptr(),
            message_template::kAccessedUnavailableVariable => return c"Cannot access '%' from debugger".as_ptr(),
            message_template::kDisposableStackIsDisposed => return c"Cannot call % on an already-disposed DisposableStack".as_ptr(),
            message_template::kNotAnAsyncDisposableStack => return c"Receiver is not an AsyncDisposableStack".as_ptr(),
            message_template::kBigIntDivZero => return c"Division by zero".as_ptr(),
            message_template::kBigIntTooBig => return c"Maximum BigInt size exceeded".as_ptr(),
            message_template::kCantSetOptionXWhenYIsUsed => return c"Can't set option % when % is used".as_ptr(),
            message_template::kDateRange => return c"Provided date is not in valid range.".as_ptr(),
            message_template::kExpectedLocation => return c"Expected letters optionally connected with underscores or hyphens for a location, got %".as_ptr(),
            message_template::kInvalidArrayBufferLength => return c"Invalid array buffer length".as_ptr(),
            message_template::kInvalidArrayBufferMaxLength => return c"Invalid array buffer max length".as_ptr(),
            message_template::kInvalidArrayBufferResizeLength => return c"%: Invalid length parameter".as_ptr(),
            message_template::kArrayBufferAllocationFailed => return c"Array buffer allocation failed".as_ptr(),
            message_template::kInvalid => return c"Invalid % : %".as_ptr(),
            message_template::kInvalidArrayLength => return c"Invalid array length".as_ptr(),
            message_template::kInvalidAtomicAccessIndex => return c"Invalid atomic access index: %".as_ptr(),
            message_template::kInvalidCalendar => return c"Invalid calendar specified: %".as_ptr(),
            message_template::kInvalidCodePoint => return c"Invalid code point %".as_ptr(),
            message_template::kInvalidCountValue => return c"Invalid count value: %".as_ptr(),
            message_template::kInvalidDataViewAccessorOffset => return c"Offset is outside the bounds of the DataView".as_ptr(),
            message_template::kInvalidDataViewLength => return c"Invalid DataView length %".as_ptr(),
            message_template::kInvalidOffset => return c"Start offset % is outside the bounds of the buffer".as_ptr(),
            message_template::kInvalidHint => return c"Invalid hint: %".as_ptr(),
            message_template::kInvalidIndex => return c"Invalid value %: not (convertible to) a safe integer".as_ptr(),
            message_template::kInvalidLanguageTag => return c"Invalid language tag: %".as_ptr(),
            message_template::kInvalidWeakMapKey => return c"Invalid value used as weak map key".as_ptr(),
            message_template::kInvalidWeakSetValue => return c"Invalid value used in weak set".as_ptr(),
            message_template::kInvalidShadowRealmEvaluateSourceText => return c"Invalid value used as source text".as_ptr(),
            message_template::kInvalidStringLength => return c"Invalid string length".as_ptr(),
            message_template::kInvalidTimeValue => return c"Invalid time value".as_ptr(),
            message_template::kInvalidTimeZone => return c"Invalid time zone specified: %".as_ptr(),
            message_template::kInvalidTypedArrayAlignment => return c"% of % should be a multiple of %".as_ptr(),
            message_template::kInvalidTypedArrayIndex => return c"Invalid typed array index".as_ptr(),
            message_template::kInvalidTypedArrayLength => return c"Invalid typed array length: %".as_ptr(),
            message_template::kLetInLexicalBinding => return c"let is disallowed as a lexically bound name".as_ptr(),
            message_template::kLocaleMatcher => return c"Illegal value for localeMatcher:%".as_ptr(),
            message_template::kMaximumFractionDigitsNotEqualMinimumFractionDigits => return c"maximumFractionDigits not equal to minimumFractionDigits".as_ptr(),
            message_template::kNormalizationForm => return c"The normalization form should be one of %.".as_ptr(),
            message_template::kOutOfMemory => return c"%: Out of memory".as_ptr(),
            message_template::kZeroDigitNumericSeparator => return c"Numeric separator can not be used after leading 0.".as_ptr(),
            message_template::kNumberFormatRange => return c"% argument must be between 0 and 100".as_ptr(),
            message_template::kTrailingNumericSeparator => return c"Numeric separators are not allowed at the end of numeric literals".as_ptr(),
            message_template::kContinuousNumericSeparator => return c"Only one underscore is allowed as numeric separator".as_ptr(),
            message_template::kPropertyValueOutOfRange => return c"% value is out of range.".as_ptr(),
            message_template::kStackOverflow => return c"Maximum call stack size exceeded".as_ptr(),
            message_template::kToPrecisionFormatRange => return c"toPrecision() argument must be between 1 and 100".as_ptr(),
            message_template::kToRadixFormatRange => return c"toString() radix argument must be between 2 and 36".as_ptr(),
            message_template::kTypedArraySetOffsetOutOfBounds => return c"offset is out of bounds".as_ptr(),
            message_template::kTypedArraySetSourceTooLarge => return c"Source is too large".as_ptr(),
            message_template::kTypedArrayTooLargeToSort => return c"Custom comparefn not supported for huge TypedArrays".as_ptr(),
            message_template::kIterableTooLargeToSum => return c"Math.sumPrecise not supported for huge iterables".as_ptr(),
            message_template::kValueOutOfRange => return c"Value % out of range for % options property %".as_ptr(),
            message_template::kCollectionGrowFailed => return c"% maximum size exceeded".as_ptr(),
            message_template::kMustBePositive => return c"% must be positive".as_ptr(),
            message_template::kArgumentIsNotUndefinedOrInteger => return c"% argument must be undefined or an integer".as_ptr(),
            message_template::kAmbiguousExport => return c"The requested module '%' contains conflicting star exports for name '%'".as_ptr(),
            message_template::kBadGetterArity => return c"Getter must not have any formal parameters.".as_ptr(),
            message_template::kBadSetterArity => return c"Setter must have exactly one formal parameter.".as_ptr(),
            message_template::kBase64ExtraBits => return c"The base64 input terminates with non-zero padding bits.".as_ptr(),
            message_template::kBase64InputRemainder => return c"The base64 input terminates with a single character, excluding padding (=).".as_ptr(),
            message_template::kBigIntInvalidString => return c"Invalid BigInt string".as_ptr(),
            message_template::kConstructorIsAccessor => return c"Class constructor may not be an accessor".as_ptr(),
            message_template::kConstructorIsGenerator => return c"Class constructor may not be a generator".as_ptr(),
            message_template::kConstructorIsAsync => return c"Class constructor may not be an async method".as_ptr(),
            message_template::kConstructorIsPrivate => return c"Class constructor may not be a private method".as_ptr(),
            message_template::kDerivedConstructorReturnedNonObject => return c"Derived constructors may only return object or undefined".as_ptr(),
            message_template::kDuplicateConstructor => return c"A class may only have one constructor".as_ptr(),
            message_template::kDuplicateExport => return c"Duplicate export of '%'".as_ptr(),
            message_template::kDuplicateProto => return c"Duplicate __proto__ fields are not allowed in object literals".as_ptr(),
            message_template::kForInOfLoopInitializer => return c"% loop variable declaration may not have an initializer.".as_ptr(),
            message_template::kForOfLet => return c"The left-hand side of a for-of loop may not start with 'let'.".as_ptr(),
            message_template::kForOfAsync => return c"The left-hand side of a for-of loop may not be 'async'.".as_ptr(),
            message_template::kForInOfLoopMultiBindings => return c"Invalid left-hand side in % loop: Must have a single binding.".as_ptr(),
            message_template::kGeneratorInSingleStatementContext => return c"Generators can only be declared at the top level or inside a block.".as_ptr(),
            message_template::kAsyncFunctionInSingleStatementContext => return c"Async functions can only be declared at the top level or inside a block.".as_ptr(),
            message_template::kIllegalBreak => return c"Illegal break statement".as_ptr(),
            message_template::kModuleExportNameWithoutFromClause => return c"String literal module export names must be followed by a 'from' clause".as_ptr(),
            message_template::kNoIterationStatement => return c"Illegal continue statement: no surrounding iteration statement".as_ptr(),
            message_template::kIllegalContinue => return c"Illegal continue statement: '%' does not denote an iteration statement".as_ptr(),
            message_template::kIllegalLanguageModeDirective => return c"Illegal '%' directive in function with non-simple parameter list".as_ptr(),
            message_template::kIllegalReturn => return c"Illegal return statement".as_ptr(),
            message_template::kIntrinsicWithSpread => return c"Intrinsic calls do not support spread arguments".as_ptr(),
            message_template::kInvalidBase64Character => return c"Found a character that cannot be part of a valid base64 string.".as_ptr(),
            message_template::kInvalidRestBindingPattern => return c"`...` must be followed by an identifier in declaration contexts".as_ptr(),
            message_template::kInvalidPropertyBindingPattern => return c"Illegal property in declaration context".as_ptr(),
            message_template::kInvalidRestAssignmentPattern => return c"`...` must be followed by an assignable reference in assignment contexts".as_ptr(),
            message_template::kInvalidEscapedReservedWord => return c"Keyword must not contain escaped characters".as_ptr(),
            message_template::kInvalidEscapedMetaProperty => return c"'%' must not contain escaped characters".as_ptr(),
            message_template::kInvalidLhsInAssignment => return c"Invalid left-hand side in assignment".as_ptr(),
            message_template::kInvalidCoverInitializedName => return c"Invalid shorthand property initializer".as_ptr(),
            message_template::kInvalidDestructuringTarget => return c"Invalid destructuring assignment target".as_ptr(),
            message_template::kInvalidLhsInFor => return c"Invalid left-hand side in for-loop".as_ptr(),
            message_template::kInvalidLhsInPostfixOp => return c"Invalid left-hand side expression in postfix operation".as_ptr(),
            message_template::kInvalidLhsInPrefixOp => return c"Invalid left-hand side expression in prefix operation".as_ptr(),
            message_template::kInvalidHexString => return c"Input string must contain hex characters in even length".as_ptr(),
            message_template::kInvalidModuleExportName => return c"Invalid module export name: contains unpaired surrogate".as_ptr(),
            message_template::kInvalidRegExpFlags => return c"Invalid flags supplied to RegExp constructor '%'".as_ptr(),
            message_template::kInvalidOrUnexpectedToken => return c"Invalid or unexpected token".as_ptr(),
            message_template::kInvalidPrivateBrandInstance => return c"Receiver must be an instance of class %".as_ptr(),
            message_template::kInvalidPrivateBrandStatic => return c"Receiver must be class %".as_ptr(),
            message_template::kInvalidPrivateBrandReinitialization => return c"Cannot initialize private methods of class % twice on the same object".as_ptr(),
            message_template::kInvalidPrivateFieldReinitialization => return c"Cannot initialize % twice on the same object".as_ptr(),
            message_template::kInvalidPrivateFieldResolution => return c"Private field '%' must be declared in an enclosing class".as_ptr(),
            message_template::kInvalidPrivateMemberRead => return c"Cannot read private member % from an object whose class did not declare it".as_ptr(),
            message_template::kInvalidPrivateMemberWrite => return c"Cannot write private member % to an object whose class did not declare it".as_ptr(),
            message_template::kInvalidPrivateMethodWrite => return c"Private method '%' is not writable".as_ptr(),
            message_template::kInvalidPrivateGetterAccess => return c"'%' was defined without a getter".as_ptr(),
            message_template::kInvalidPrivateSetterAccess => return c"'%' was defined without a setter".as_ptr(),
            message_template::kInvalidSizeValue => return c"'%' is an invalid size".as_ptr(),
            message_template::kInvalidUnusedPrivateStaticMethodAccessedByDebugger => return c"Unused static private method '%' cannot be accessed at debug time".as_ptr(),
            message_template::kInvalidUsingInForInLoop => return c"Invalid 'using' in for-in loop".as_ptr(),
            message_template::kJsonParseUnexpectedEOS => return c"Unexpected end of JSON input".as_ptr(),
            message_template::kJsonParseUnexpectedTokenNumber => return c"Unexpected number in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnexpectedTokenString => return c"Unexpected string in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnterminatedString => return c"Unterminated string in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedPropNameOrRBrace => return c"Expected property name or '}' in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedCommaOrRBrack => return c"Expected ',' or ']' after array element in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedCommaOrRBrace => return c"Expected ',' or '}' after property value in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedDoubleQuotedPropertyName => return c"Expected double-quoted property name in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExponentPartMissingNumber => return c"Exponent part is missing a number in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseExpectedColonAfterPropertyName => return c"Expected ':' after property name in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnterminatedFractionalNumber => return c"Unterminated fractional number in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseUnexpectedNonWhiteSpaceCharacter => return c"Unexpected non-whitespace character after JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseBadEscapedCharacter => return c"Bad escaped character in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseBadControlCharacter => return c"Bad control character in string literal in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseBadUnicodeEscape => return c"Bad Unicode escape in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseNoNumberAfterMinusSign => return c"No number after minus sign in JSON at position % (line % column %)".as_ptr(),
            message_template::kJsonParseShortString => return c"\"%\" is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenShortString => return c"Unexpected token '%', \"%\" is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenSurroundStringWithContext => return c"Unexpected token '%', ...\"%\"... is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenEndStringWithContext => return c"Unexpected token '%', ...\"%\" is not valid JSON".as_ptr(),
            message_template::kJsonParseUnexpectedTokenStartStringWithContext => return c"Unexpected token '%', \"%\"... is not valid JSON".as_ptr(),
            message_template::kLabelRedeclaration => return c"Label '%' has already been declared".as_ptr(),
            message_template::kLabelledFunctionDeclaration => return c"Labelled function declaration not allowed as the body of a control flow structure".as_ptr(),
            message_template::kMalformedArrowFunParamList => return c"Malformed arrow function parameter list".as_ptr(),
            message_template::kMalformedRegExp => return c"Invalid regular expression: /%/%: %".as_ptr(),
            message_template::kMalformedRegExpFlags => return c"Invalid regular expression flags".as_ptr(),
            message_template::kModuleExportUndefined => return c"Export '%' is not defined in module".as_ptr(),
            message_template::kMissingFunctionName => return c"Function statements require a function name".as_ptr(),
            message_template::kMismatchedCalendars => return c"Mismatched calendars.".as_ptr(),
            message_template::kHtmlCommentInModule => return c"HTML comments are not allowed in modules".as_ptr(),
            message_template::kMultipleDefaultsInSwitch => return c"More than one default clause in switch statement".as_ptr(),
            message_template::kNewlineAfterThrow => return c"Illegal newline after throw".as_ptr(),
            message_template::kNoCatchOrFinally => return c"Missing catch or finally after try".as_ptr(),
            message_template::kParamAfterRest => return c"Rest parameter must be last formal parameter".as_ptr(),
            message_template::kFlattenPastSafeLength => return c"Flattening % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".as_ptr(),
            message_template::kPushPastSafeLength => return c"Pushing % elements on an array-like of length % is disallowed, as the total surpasses 2**53-1".as_ptr(),
            message_template::kElementAfterRest => return c"Rest element must be last element".as_ptr(),
            message_template::kBadSetterRestParameter => return c"Setter function argument must not be a rest parameter".as_ptr(),
            message_template::kParamDupe => return c"Duplicate parameter name not allowed in this context".as_ptr(),
            message_template::kArgStringTerminatesParametersEarly => return c"Arg string terminates parameters early".as_ptr(),
            message_template::kUnexpectedEndOfArgString => return c"Unexpected end of arg string".as_ptr(),
            message_template::kRestDefaultInitializer => return c"Rest parameter may not have a default initializer".as_ptr(),
            message_template::kRuntimeWrongNumArgs => return c"Runtime function given wrong number of arguments".as_ptr(),
            message_template::kSuperNotCalled => return c"Must call super constructor in derived class before accessing 'this' or returning from derived constructor".as_ptr(),
            message_template::kSingleFunctionLiteral => return c"Single function literal required".as_ptr(),
            message_template::kSloppyFunction => return c"In non-strict mode code, functions can only be declared at top level, inside a block, or as the body of an if statement.".as_ptr(),
            message_template::kSpeciesNotConstructor => return c"object.constructor[Symbol.species] is not a constructor".as_ptr(),
            message_template::kStrictDelete => return c"Delete of an unqualified identifier in strict mode.".as_ptr(),
            message_template::kStrictEvalArguments => return c"Unexpected eval or arguments in strict mode".as_ptr(),
            message_template::kStrictFunction => return c"In strict mode code, functions can only be declared at top level or inside a block.".as_ptr(),
            message_template::kStrictOctalLiteral => return c"Octal literals are not allowed in strict mode.".as_ptr(),
            message_template::kStrictDecimalWithLeadingZero => return c"Decimals with leading zeros are not allowed in strict mode.".as_ptr(),
            message_template::kStrictOctalEscape => return c"Octal escape sequences are not allowed in strict mode.".as_ptr(),
            message_template::kStrict8Or9Escape => return c"\\8 and \\9 are not allowed in strict mode.".as_ptr(),
            message_template::kStrictWith => return c"Strict mode code may not include a with statement".as_ptr(),
            message_template::kTemplateOctalLiteral => return c"Octal escape sequences are not allowed in template strings.".as_ptr(),
            message_template::kTemplate8Or9Escape => return c"\\8 and \\9 are not allowed in template strings.".as_ptr(),
            message_template::kThisFormalParameter => return c"'this' is not a valid formal parameter name".as_ptr(),
            message_template::kAwaitBindingIdentifier => return c"'await' is not a valid identifier name in an async function".as_ptr(),
            message_template::kAwaitExpressionFormalParameter => return c"Illegal await-expression in formal parameters of async function".as_ptr(),
            message_template::kTooManyArguments => return c"Too many arguments in function call (only 65525 allowed)".as_ptr(),
            message_template::kTooManyParameters => return c"Too many parameters in function definition (only 65534 allowed)".as_ptr(),
            message_template::kTooManyProperties => return c"Too many properties to enumerate".as_ptr(),
            message_template::kTooManySpreads => return c"Literal containing too many nested spreads (up to 65534 allowed)".as_ptr(),
            message_template::kTooManyVariables => return c"Too many variables declared (only 4194303 allowed)".as_ptr(),
            message_template::kTooManyEvals => return c"Too many eval calls in script".as_ptr(),
            message_template::kTooManyElementsInPromiseCombinator => return c"Too many elements passed to Promise.%".as_ptr(),
            message_template::kTypedArrayTooShort => return c"Derived TypedArray constructor created an array which was too small".as_ptr(),
            message_template::kUnexpectedEOS => return c"Unexpected end of input".as_ptr(),
            message_template::kUnexpectedPrivateField => return c"Unexpected private field".as_ptr(),
            message_template::kUnexpectedReserved => return c"Unexpected reserved word".as_ptr(),
            message_template::kUnexpectedStrictReserved => return c"Unexpected strict mode reserved word".as_ptr(),
            message_template::kUnexpectedSuper => return c"'super' keyword unexpected here".as_ptr(),
            message_template::kUnexpectedNewTarget => return c"new.target expression is not allowed here".as_ptr(),
            message_template::kUnexpectedTemplateString => return c"Unexpected template string".as_ptr(),
            message_template::kUnexpectedToken => return c"Unexpected token '%'".as_ptr(),
            message_template::kUnexpectedTokenUnaryExponentiation => return c"Unary operator used immediately before exponentiation expression. Parenthesis must be used to disambiguate operator precedence".as_ptr(),
            message_template::kUnexpectedTokenIdentifier => return c"Unexpected identifier '%'".as_ptr(),
            message_template::kUnexpectedTokenNumber => return c"Unexpected number".as_ptr(),
            message_template::kUnexpectedTokenString => return c"Unexpected string".as_ptr(),
            message_template::kUnexpectedTokenRegExp => return c"Unexpected regular expression".as_ptr(),
            message_template::kUnexpectedLexicalDeclaration => return c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
            message_template::kUnknownLabel => return c"Undefined label '%'".as_ptr(),
            message_template::kUnresolvableExport => return c"The requested module '%' does not provide an export named '%'".as_ptr(),
            message_template::kUnterminatedArgList => return c"missing ) after argument list".as_ptr(),
            message_template::kUnterminatedRegExp => return c"Invalid regular expression: missing /".as_ptr(),
            message_template::kUnterminatedTemplate => return c"Unterminated template literal".as_ptr(),
            message_template::kUnterminatedTemplateExpr => return c"Missing } in template expression".as_ptr(),
            message_template::kFoundNonCallableHasInstance => return c"Found non-callable @@hasInstance".as_ptr(),
            message_template::kInvalidHexEscapeSequence => return c"Invalid hexadecimal escape sequence".as_ptr(),
            message_template::kInvalidUnicodeEscapeSequence => return c"Invalid Unicode escape sequence".as_ptr(),
            message_template::kUndefinedUnicodeCodePoint => return c"Undefined Unicode code-point".as_ptr(),
            message_template::kYieldInParameter => return c"Yield expression not allowed in formal parameter".as_ptr(),
            message_template::kCodeGenFromStrings => return c"%".as_ptr(),
            message_template::kNoSideEffectDebugEvaluate => return c"Possible side-effect in debug-evaluate".as_ptr(),
            message_template::kURIMalformed => return c"URI malformed".as_ptr(),
            message_template::kWasmTrapUnreachable => return c"unreachable".as_ptr(),
            message_template::kWasmTrapMemOutOfBounds => return c"memory access out of bounds".as_ptr(),
            message_template::kWasmTrapUnalignedAccess => return c"operation does not support unaligned accesses".as_ptr(),
            message_template::kWasmTrapDivByZero => return c"divide by zero".as_ptr(),
            message_template::kWasmTrapDivUnrepresentable => return c"divide result unrepresentable".as_ptr(),
            message_template::kWasmTrapRemByZero => return c"remainder by zero".as_ptr(),
            message_template::kWasmTrapFloatUnrepresentable => return c"float unrepresentable in integer range".as_ptr(),
            message_template::kWasmTrapTableOutOfBounds => return c"table index is out of bounds".as_ptr(),
            message_template::kWasmTrapNullFunc => return c"null function".as_ptr(),
            message_template::kWasmTrapFuncSigMismatch => return c"function signature mismatch".as_ptr(),
            message_template::kWasmTrapMultiReturnLengthMismatch => return c"multi-return length mismatch".as_ptr(),
            message_template::kWasmTrapJSTypeError => return c"type incompatibility when transforming from/to JS".as_ptr(),
            message_template::kWasmTrapDataSegmentOutOfBounds => return c"data segment out of bounds".as_ptr(),
            message_template::kWasmTrapElementSegmentOutOfBounds => return c"element segment out of bounds".as_ptr(),
            message_template::kWasmTrapRethrowNull => return c"rethrowing null value".as_ptr(),
            message_template::kWasmTrapNullDereference => return c"dereferencing a null pointer".as_ptr(),
            message_template::kWasmTrapIllegalCast => return c"illegal cast".as_ptr(),
            message_template::kWasmTrapArrayOutOfBounds => return c"array element access out of bounds".as_ptr(),
            message_template::kWasmTrapArrayTooLarge => return c"requested new array is too large".as_ptr(),
            message_template::kWasmTrapStringInvalidUtf8 => return c"invalid UTF-8 string".as_ptr(),
            message_template::kWasmTrapStringInvalidWtf8 => return c"invalid WTF-8 string".as_ptr(),
            message_template::kWasmTrapStringOffsetOutOfBounds => return c"string offset out of bounds".as_ptr(),
            message_template::kWasmTrapResume => return c"WasmFX: resuming an invalid continuation".as_ptr(),
            message_template::kWasmTrapSuspend => return c"WasmFX: unhandled suspend".as_ptr(),
            message_template::kWasmTrapSwitch => return c"WasmFX: switching from central stack".as_ptr(),
            message_template::kWasmSuspendError => return c"trying to suspend without WebAssembly.promising".as_ptr(),
            message_template::kWasmFXSuspendError => return c"WasmFX: unhandled suspend".as_ptr(),
            message_template::kWasmTrapStringIsolatedSurrogate => return c"Failed to encode string as UTF-8: contains unpaired surrogate".as_ptr(),
            message_template::kWasmSuspendJSFrames => return c"trying to suspend JS frames".as_ptr(),
            message_template::kWasmExceptionError => return c"wasm exception".as_ptr(),
            message_template::kWasmObjectsAreOpaque => return c"WebAssembly objects are opaque".as_ptr(),
            message_template::kDataCloneError => return c"% could not be cloned.".as_ptr(),
            message_template::kDataCloneErrorOutOfMemory => return c"Data cannot be cloned, out of memory.".as_ptr(),
            message_template::kDataCloneErrorDetachedArrayBuffer => return c"An ArrayBuffer is detached and could not be cloned.".as_ptr(),
            message_template::kDataCloneErrorNonDetachableArrayBuffer => return c"ArrayBuffer is not detachable and could not be cloned.".as_ptr(),
            message_template::kDataCloneErrorSharedArrayBufferTransferred => return c"A SharedArrayBuffer could not be cloned. SharedArrayBuffer must not be transferred.".as_ptr(),
            message_template::kDataCloneDeserializationError => return c"Unable to deserialize cloned data.".as_ptr(),
            message_template::kDataCloneDeserializationVersionError => return c"Unable to deserialize cloned data due to invalid or unsupported version.".as_ptr(),
            message_template::kTraceEventCategoryError => return c"Trace event category must be a string.".as_ptr(),
            message_template::kTraceEventNameError => return c"Trace event name must be a string.".as_ptr(),
            message_template::kTraceEventNameLengthError => return c"Trace event name must not be an empty string.".as_ptr(),
            message_template::kTraceEventPhaseError => return c"Trace event phase must be a number.".as_ptr(),
            message_template::kTraceEventIDError => return c"Trace event id must be a number.".as_ptr(),
            message_template::kInvalidWeakRefsUnregisterToken => return c"Invalid unregisterToken ('%')".as_ptr(),
            message_template::kWeakRefsCleanupMustBeCallable => return c"FinalizationRegistry: cleanup must be callable".as_ptr(),
            message_template::kInvalidWeakRefsRegisterTarget => return c"FinalizationRegistry.prototype.register: invalid target".as_ptr(),
            message_template::kWeakRefsRegisterTargetAndHoldingsMustNotBeSame => return c"FinalizationRegistry.prototype.register: target and holdings must not be same".as_ptr(),
            message_template::kInvalidWeakRefsWeakRefConstructorTarget => return c"WeakRef: invalid target".as_ptr(),
            message_template::kOptionalChainingNoNew => return c"Invalid optional chain from new expression".as_ptr(),
            message_template::kOptionalChainingNoSuper => return c"Invalid optional chain from super property".as_ptr(),
            message_template::kOptionalChainingNoTemplate => return c"Invalid tagged template on optional chain".as_ptr(),
            message_template::kAllPromisesRejected => return c"All promises were rejected".as_ptr(),
            message_template::kCannotDeepFreezeObject => return c"Cannot DeepFreeze object of type %".as_ptr(),
            message_template::kCannotDeepFreezeValue => return c"Cannot DeepFreeze non-const value %".as_ptr(),
            message_template::kSuppressedErrorDuringDisposal => return c"An error was suppressed during disposal".as_ptr(),
            message_template::kExpectAnObjectWithUsing => return c"An object is expected with `using` declarations".as_ptr(),
            message_template::kDefineDisallowedPrivateMethod => return c"Cannot add private methods of class %, object is not extensible".as_ptr(),
            message_template::kMessageCount => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TryFormat(
        isolate: *mut Isolate,
        index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<String_>>,
    ) -> MaybeHandle<String_> {
        let template_string = Self::TemplateString(index);
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        let mut remaining_args = args;
        let mut c = template_string;
        while *c != 0 {
            if *c as u8 == b'%' {
                // %% results in verbatim %.
                if *c.add(1) as u8 == b'%' {
                    c = c.add(1);
                    IncrementalStringBuilder::AppendCharacter(builder, b'%');
                } else if remaining_args.empty() {
                    V8_Fatal(
                        c"Missing argument to template (got %zu): %s".as_ptr(),
                        rt::va!(args.size(), template_string),
                    );
                } else {
                    let arg = *remaining_args.op_index(0);
                    base_Vector_d161b::<DirectHandle<String_>>::op_add_assign(&raw mut remaining_args, 1);
                    IncrementalStringBuilder::AppendString_DirectHandle_String_(builder, arg);
                }
            } else {
                IncrementalStringBuilder::AppendCharacter(builder, *c as u8);
            }
            c = c.add(1);
        }
        if !remaining_args.empty() {
            V8_Fatal(
                c"Too many arguments to template (expected %zu, got %zu): %s".as_ptr(),
                rt::va!(args.size().wrapping_sub(remaining_args.size()), args.size(), template_string),
            );
        }
        indirect_handle_String_(IncrementalStringBuilder::Finish(builder, kThrowOnError), isolate)
    }
}

impl ErrorUtils {
    pub unsafe fn Construct(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<Object>,
        message: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSObject> {
        let mut mode = SKIP_FIRST;
        let mut caller = DirectHandle::<Object>::new();
        // When we're passed a JSFunction as new target, we can skip frames until that
        // specific function is seen instead of unconditionally skipping the first
        // frame.
        if IsJSFunction(new_target.internal_op_deref_const_1a7e3()) {
            mode = SKIP_UNTIL_SEEN;
            caller = new_target;
        }
        MaybeDirectHandle::<JSObject>::internal_new_T_271_1b3f5(Self::Construct_FrameSkipMode(
            isolate,
            target,
            new_target,
            message,
            options,
            mode,
            caller,
            error_utils_stack_trace_collection::kEnabled,
        ))
    }

    pub unsafe fn Construct_FrameSkipMode(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<Object>,
        mut message: DirectHandle<Object>,
        options: DirectHandle<Object>,
        mode: FrameSkipMode,
        caller: DirectHandle<Object>,
        stack_trace_collection: ErrorUtils_StackTraceCollection,
    ) -> MaybeHandle<JSObject> {
        if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
            // Abort range errors in correctness fuzzing, as their causes differ
            // across correctness-fuzzing scenarios.
            if target.is_identical_to::<JSFunction>(Isolate::range_error_function(isolate)) {
                FatalNoSecurityImpact(c"Aborting on range error".as_ptr(), rt::va!());
            }
            // Ignore error messages in correctness fuzzing, because the spec leaves
            // room for undefined behavior.
            message = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Message suppressed for fuzzers (--correctness-fuzzer-suppressions)".as_ptr(),
                    __size_: 66,
                    _of: std::marker::PhantomData,
                },
            ));
        }
        // 1. If NewTarget is undefined, let newTarget be the active function object,
        // else let newTarget be NewTarget.
        let new_target_recv: DirectHandle<JSReceiver> = if IsJSReceiver(new_target.internal_op_deref_const_1a7e3()) {
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(new_target, SourceLocation::CurrentIfDebug())
        } else {
            internal_Cast_T_SourceLocation_520_cef79::<JSFunction, JSReceiver>(target, SourceLocation::CurrentIfDebug())
        };
        // 2. Let O be ? OrdinaryCreateFromConstructor(newTarget, "%ErrorPrototype%",
        //    « [[ErrorData]] »).
        let mut err = Handle::<JSObject>::new();
        if !JSObject::New(
            target,
            new_target_recv,
            DirectHandle::<AllocationSite>::new(),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        )
        .internal_To_T_const_80_722a3(&raw mut err)
        {
            return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
        }
        // 3. If message is not undefined, then
        //  a. Let msg be ? ToString(message).
        //  b. Let msgDesc be the PropertyDescriptor{[[Value]]: msg, [[Writable]]:
        //     true, [[Enumerable]]: false, [[Configurable]]: true}.
        //  c. Perform ! DefinePropertyOrThrow(O, "message", msgDesc).
        // 4. Return O.
        if !IsUndefined(message.internal_op_deref_const_1a7e3()) {
            let mut msg_string = DirectHandle::<String_>::new();
            if !Object::ToString_Object_DirectHandle(isolate, message)
                .internal_To_T_const_289_0bbc7(&raw mut msg_string)
            {
                return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
            if JSObject::SetOwnPropertyIgnoreAttributes(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(err),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_message_string_ed18c(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<String_>(msg_string),
                DONT_ENUM,
            )
            .IsEmpty()
            {
                return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
            }
            if (*v8_flags.p()).use_original_message_for_stack_trace.to_bool() {
                if JSObject::SetOwnPropertyIgnoreAttributes(
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(err),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                        FactoryBase::<Factory>::internal_error_message_symbol_7e9aa(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    DirectHandle::<Object>::new_T_669::<String_>(msg_string),
                    DONT_ENUM,
                )
                .IsEmpty()
                {
                    return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                }
            }
        }
        if !IsUndefined(options.internal_op_deref_const_1a7e3()) {
            // If Type(options) is Object and ? HasProperty(options, "cause") then
            //   a. Let cause be ? Get(options, "cause").
            //   b. Perform ! CreateNonEnumerableDataPropertyOrThrow(O, "cause", cause).
            let cause_string = DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_cause_string_76742(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            if IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
                let js_options = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                    options,
                    SourceLocation::CurrentIfDebug(),
                );
                let has_cause = JSReceiver::HasProperty_Isolate_ptr(isolate, js_options, cause_string);
                if has_cause.v8_IsNothing_const_179c1() {
                    return MaybeHandle::<JSObject>::new();
                }
                if Maybe::<bool>::v8_ToChecked_const_dd023(&raw const has_cause) {
                    let mut cause = DirectHandle::<Object>::new();
                    if !JSReceiver::GetProperty_DirectHandle_Name(isolate, js_options, cause_string)
                        .internal_To_T_const_85_50569(&raw mut cause)
                    {
                        return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                    }
                    if JSObject::SetOwnPropertyIgnoreAttributes(
                        DirectHandle::<JSObject>::internal_new_T_674_f08ef(err),
                        cause_string,
                        cause,
                        DONT_ENUM,
                    )
                    .IsEmpty()
                    {
                        return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                    }
                }
            }
        }
        match stack_trace_collection {
            error_utils_stack_trace_collection::kEnabled => {
                if Isolate::CaptureAndSetErrorStack(
                    isolate,
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(err),
                    mode,
                    indirect_handle_Isolate_ptr::<Object>(caller, isolate),
                )
                .IsEmpty()
                {
                    return MaybeHandle::<JSObject>::new_NullMaybeType(kNullMaybe);
                }
            }
            error_utils_stack_trace_collection::kDisabled => {}
            _ => {}
        }
        MaybeHandle::<JSObject>::new_T_39::<JSObject>(err)
    }
}

pub unsafe fn GetStringPropertyOrDefault(
    isolate: *mut Isolate,
    recv: DirectHandle<JSReceiver>,
    key: DirectHandle<String_>,
    default_str: Handle<String_>,
) -> MaybeHandle<String_> {
    let mut obj = Handle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(isolate, recv, DirectHandle::<Name>::new_T_669::<String_>(key))
        .internal_To_T_const_80_722a3(&raw mut obj)
    {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    let mut str_ = Handle::<String_>::new();
    if IsUndefined(obj.internal_op_deref_const_2e33d()) {
        str_ = default_str;
    } else if !Object::ToString_Object_Handle(isolate, obj).internal_To_T_const_80_722a3(&raw mut str_) {
        return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
    }
    MaybeHandle::<String_>::new_T_39::<String_>(str_)
}

impl ErrorUtils {
    /// ES6 section 19.5.3.4 Error.prototype.toString ( )
    pub unsafe fn ToString(
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        message_source: ErrorUtils_ToStringMessageSource,
    ) -> MaybeHandle<String_> {
        // 1. Let O be the this value.
        // 2. If Type(O) is not Object, throw a TypeError exception.
        let mut recv = DirectHandle::<JSReceiver>::new();
        if !TryCast_JSReceiver_Object_DirectHandle(receiver, &raw mut recv) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kIncompatibleMethodReceiver,
                        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Error.prototype.toString".as_ptr(),
                            allocation_type::kYoung,
                        ),
                        receiver,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 3. Let name be ? Get(O, "name").
        // 4. If name is undefined, let name be "Error"; otherwise let name be
        // ? ToString(name).
        let name_key = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_name_string_1aaa9(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        let name_default = Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_Error_string_3405c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        let mut name = Handle::<String_>::new();
        if !GetStringPropertyOrDefault(isolate, recv, name_key, name_default)
            .internal_To_T_const_80_722a3(&raw mut name)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        // 5. Let msg be ? Get(O, "message").
        // 6. If msg is undefined, let msg be the empty String; otherwise let msg be
        // ? ToString(msg).
        let mut msg = Handle::<String_>::new();
        let msg_default = Handle::<String_>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        if message_source == error_utils_to_string_message_source::kPreferOriginalMessage {
            // V8-specific extension for Error.stack: Use the original message with
            // which the Error constructor was called. This keeps Error.stack consistent
            // w.r.t. "message" property changes regardless of the time when Error.stack
            // is accessed the first time.
            //
            // If |recv| was not constructed with %Error%, use the "message" property.
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
                it,
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSReceiver>(recv),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_error_message_symbol_7e9aa(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                LookupIterator::OWN_SKIP_INTERCEPTOR,
            );
            let mut result =
                JSReceiver::GetDataProperty(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true));
            if LookupIterator::IsFound(it) && IsUndefined(result.internal_op_deref_const_2e33d()) {
                msg = msg_default;
            } else if LookupIterator::IsFound(it) {
                if !Object::ToString_Object_Handle(isolate, result).internal_To_T_const_80_722a3(&raw mut msg) {
                    return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
                }
            }
        }
        if msg.base.is_null() {
            let msg_key = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_message_string_ed18c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            if !GetStringPropertyOrDefault(isolate, recv, msg_key, msg_default)
                .internal_To_T_const_80_722a3(&raw mut msg)
            {
                return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
        }
        // 7. If name is the empty String, return msg.
        // 8. If msg is the empty String, return name.
        if String_::length(name.internal_op_arrow_const_e867b().op_arrow()) == 0 {
            return MaybeHandle::<String_>::new_T_39::<String_>(msg);
        }
        if String_::length(msg.internal_op_arrow_const_e867b().op_arrow()) == 0 {
            return MaybeHandle::<String_>::new_T_39::<String_>(name);
        }
        // 9. Return the result of concatenating name, the code unit 0x003A (COLON),
        // the code unit 0x0020 (SPACE), and msg.
        rt::local!(builder, IncrementalStringBuilder);
        IncrementalStringBuilder::ctor(builder, isolate);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            DirectHandle::<String_>::internal_new_T_674_f08ef(name),
        );
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c": ".as_ptr() as *const [i8; 3]);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            DirectHandle::<String_>::internal_new_T_674_f08ef(msg),
        );
        let mut result = Handle::<String_>::new();
        if !indirect_handle_String_(IncrementalStringBuilder::Finish(builder, kThrowOnError), isolate)
            .internal_To_T_const_80_722a3(&raw mut result)
        {
            return MaybeHandle::<String_>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<String_>::new_T_39::<String_>(result)
    }

    pub unsafe fn MakeGenericError(
        isolate: *mut Isolate,
        constructor: DirectHandle<JSFunction>,
        index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
        mode: FrameSkipMode,
    ) -> Handle<JSObject> {
        // No JS execution may happen here as the message is already a string, and
        // callers rely on this for sandbox guarantees.
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
        let _no_js = rt::guard(no_js);
        if (*v8_flags.p()).clear_exceptions_on_js_entry.to_bool() {
            // This function used to be implemented in JavaScript, and JSEntry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            Isolate::clear_exception(isolate);
            Isolate::clear_pending_message(isolate);
        }
        let msg = MessageFormatter::Format(isolate, index, args);
        let options = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let no_caller = DirectHandle::<Object>::new();
        // The call below can't fail because constructor is a builtin.
        Self::Construct_FrameSkipMode(
            isolate,
            constructor,
            DirectHandle::<Object>::new_T_669::<JSFunction>(constructor),
            DirectHandle::<Object>::new_T_669::<String_>(msg),
            options,
            mode,
            no_caller,
            error_utils_stack_trace_collection::kEnabled,
        )
        .ToHandleChecked()
    }

    pub unsafe fn ShadowRealmConstructTypeErrorCopy(
        isolate: *mut Isolate,
        original: DirectHandle<Object>,
        index: MessageTemplate,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) -> DirectHandle<JSObject> {
        if (*v8_flags.p()).clear_exceptions_on_js_entry.to_bool() {
            // This function used to be implemented in JavaScript, and JSEntry
            // clears any exceptions - so whenever we'd call this from C++,
            // exceptions would be cleared. Preserve this behavior.
            Isolate::clear_exception(isolate);
            Isolate::clear_pending_message(isolate);
        }
        let msg = MessageFormatter::Format(isolate, index, args);
        let options = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let mut maybe_error_object = DirectHandle::<JSObject>::new();
        let mut error_stack = DirectHandle::<Object>::new();
        let mut collection = error_utils_stack_trace_collection::kEnabled;
        if IsJSObject(original.internal_op_deref_const_1a7e3()) {
            maybe_error_object = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(
                original,
                SourceLocation::CurrentIfDebug(),
            );
            if !Self::GetFormattedStack(isolate, maybe_error_object)
                .internal_ToHandle_T_const_282_87837(&raw mut error_stack)
            {
                let exception = direct_handle_Object(Isolate::exception(isolate), isolate);
                Isolate::clear_exception(isolate);
                // Return a new side-effect-free TypeError to be loud about inner error.
                let string = Object::NoSideEffectsToString(isolate, exception);
                return DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate),
                        message_template::kShadowRealmErrorStackThrows,
                        string,
                    ),
                );
            } else if IsNullOrUndefined(error_stack.internal_op_deref_const_1a7e3()) {
                // If the error stack property is null or undefined, create a new error.
                collection = error_utils_stack_trace_collection::kEnabled;
            } else if IsPrimitive(error_stack.internal_op_deref_const_1a7e3()) {
                // If the error stack property is found (must be a formatted string, not
                // an unformatted FixedArray), set collection to disabled and reuse the
                // existing stack. If the `Error.prepareStackTrace` returned a primitive,
                // use it as the stack as well.
                collection = error_utils_stack_trace_collection::kDisabled;
            } else {
                // The error stack property is an arbitrary value. Return a new TypeError
                // about the non-string value.
                let string = Object::NoSideEffectsToString(isolate, error_stack);
                return DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate),
                        message_template::kShadowRealmErrorStackNonString,
                        string,
                    ),
                );
            }
        }
        let no_caller = DirectHandle::<Object>::new();
        let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::type_error_function(isolate));
        let new_error = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Self::Construct_FrameSkipMode(
                isolate,
                constructor,
                DirectHandle::<Object>::new_T_669::<JSFunction>(constructor),
                DirectHandle::<Object>::new_T_669::<String_>(msg),
                options,
                SKIP_NONE,
                no_caller,
                collection,
            )
            .ToHandleChecked(),
        );
        // If collection is disabled, reuse the existing stack string from the
        // original error object.
        if collection == error_utils_stack_trace_collection::kDisabled {
            // Error stack symbol is a private symbol and set it on an error object
            // created from built-in error constructor should not throw.
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(new_error),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                error_stack,
                store_origin::kMaybeKeyed,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            )
            .Check();
        }
        new_error
    }
}

pub unsafe fn ComputeLocation(isolate: *mut Isolate, target: *mut MessageLocation) -> bool {
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    if !JavaScriptStackFrameIterator::done(it) {
        // Compute the location from the function and the relocation info of the
        // baseline code. For optimized code this will use the deoptimization
        // information to get canonical location information.
        rt::local!(summaries, FrameSummaries);
        let this_1 = JavaScriptStackFrameIterator::frame(it) as *const CommonFrameWithJSLinkage;
        ((**(this_1 as *const *const CommonFrameWithJSLinkage_vtable)).Summarize)(
            summaries,
            this_1,
            rt::same_bytes(StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true)),
        );
        let _summaries = rt::guard(summaries);
        if FrameSummaries::size(summaries) == 0 {
            return false;
        }
        let summary = FrameSummary::AsJavaScript(SmallVector_FrameSummary_3::back(&raw mut (*summaries).frames));
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(
                FrameSummary_JavaScriptFrameSummary::function(summary).internal_op_arrow_const_e867b().op_arrow(),
            ),
            isolate,
        );
        let script = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                SharedFunctionInfo::script(shared.internal_op_arrow_const_e867b().op_arrow()).base,
            ),
            isolate,
        );
        SharedFunctionInfo::EnsureSourcePositionsAvailable(
            isolate,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared),
        );
        let pos = AbstractCode::SourcePosition(
            FrameSummary_JavaScriptFrameSummary::abstract_code(summary).internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            FrameSummary_JavaScriptFrameSummary::code_offset(summary),
        );
        if IsScript(script.internal_op_deref_const_2e33d())
            && !IsUndefined_Tagged_HeapObject(
                Script::source(
                    internal_Cast_T_SourceLocation_520_d4b93::<Object, Script>(
                        script,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
                .base,
            )
        {
            let casted_script =
                internal_Cast_T_SourceLocation_520_d4b93::<Object, Script>(script, SourceLocation::CurrentIfDebug());
            {
                rt::local!(t_2, MessageLocation);
                MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                    t_2,
                    casted_script,
                    pos,
                    pos.wrapping_add(1),
                    shared,
                );
                *target = *t_2;
            }
            return true;
        }
    }
    false
}

pub unsafe fn BuildDefaultCallSite(isolate: *mut Isolate, object: DirectHandle<Object>) -> DirectHandle<String_> {
    rt::local!(builder, IncrementalStringBuilder);
    IncrementalStringBuilder::ctor(builder, isolate);
    IncrementalStringBuilder::AppendString_DirectHandle_String_(
        builder,
        DirectHandle::<String_>::internal_new_T_674_f08ef(Object::TypeOf(isolate, object)),
    );
    if IsString(object.internal_op_deref_const_1a7e3()) {
        IncrementalStringBuilder::AppendCStringLiteral::<3, 3>(builder, c" \"".as_ptr() as *const [i8; 3]);
        let string =
            internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(object, SourceLocation::CurrentIfDebug());
        // This threshold must be sufficiently far below String::kMaxLength that
        // the {builder}'s result can never exceed that limit.
        let kMaxPrintedStringLength: i32 = 100;
        IncrementalStringBuilder::AppendStringCapped(builder, string, kMaxPrintedStringLength as u32);
        IncrementalStringBuilder::AppendCStringLiteral::<2, 2>(builder, c"\"".as_ptr() as *const [i8; 2]);
    } else if IsNull(object.internal_op_deref_const_1a7e3()) {
        IncrementalStringBuilder::AppendCStringLiteral::<6, 6>(builder, c" null".as_ptr() as *const [i8; 6]);
    } else if IsTrue(object.internal_op_deref_const_1a7e3()) {
        IncrementalStringBuilder::AppendCStringLiteral::<6, 6>(builder, c" true".as_ptr() as *const [i8; 6]);
    } else if IsFalse(object.internal_op_deref_const_1a7e3()) {
        IncrementalStringBuilder::AppendCStringLiteral::<7, 7>(builder, c" false".as_ptr() as *const [i8; 7]);
    } else if IsNumber(object.internal_op_deref_const_1a7e3()) {
        IncrementalStringBuilder::AppendCharacter(builder, b' ');
        IncrementalStringBuilder::AppendString_DirectHandle_String_(
            builder,
            DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    object,
                    number_cache_mode::kBoth,
                ),
            ),
        );
    }
    IncrementalStringBuilder::Finish(builder, kThrowOnError).ToHandleChecked()
}

pub unsafe fn RenderCallSite(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    location: *mut MessageLocation,
    hint: *mut CallPrinter_ErrorHint,
) -> DirectHandle<String_> {
    if ComputeLocation(isolate, location) {
        let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(
            isolate,
            MessageLocation::shared(location).internal_op_deref_const_a21ff(),
        );
        UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
        let mut compile_state = UnoptimizedCompileState::new();
        let _compile_state = rt::guard(&raw mut compile_state);
        rt::local!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        rt::local!(info, ParseInfo);
        ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
        let _info = rt::guard(info);
        if ParseAny(
            info,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(MessageLocation::shared(location)),
            isolate,
            StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(false),
        ) {
            AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
            rt::local!(printer, CallPrinter);
            CallPrinter::ctor(
                printer,
                isolate,
                SharedFunctionInfo::IsUserJavaScript(
                    MessageLocation::shared(location).internal_op_arrow_const_e867b().op_arrow(),
                ),
                call_printer_spread_error_in_args_hint::kNoErrorInArgs,
            );
            let _printer = rt::guard(printer);
            let str_ = CallPrinter::Print_FunctionLiteral_ptr(
                printer,
                ParseInfo::literal(info),
                MessageLocation::start_pos(location),
            );
            *hint = CallPrinter::GetErrorHint(printer);
            if String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
                return str_;
            }
        }
    }
    BuildDefaultCallSite(isolate, object)
}

pub unsafe fn UpdateErrorTemplate(hint: CallPrinter_ErrorHint, default_id: MessageTemplate) -> MessageTemplate {
    match hint {
        call_printer_error_hint::kNormalIterator => return message_template::kNotIterable,
        call_printer_error_hint::kCallAndNormalIterator => return message_template::kNotCallableOrIterable,
        call_printer_error_hint::kAsyncIterator => return message_template::kNotAsyncIterable,
        call_printer_error_hint::kCallAndAsyncIterator => return message_template::kNotCallableOrAsyncIterable,
        call_printer_error_hint::kNone => return default_id,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ErrorUtils {
    pub unsafe fn NewIteratorError(isolate: *mut Isolate, source: DirectHandle<Object>) -> DirectHandle<JSObject> {
        rt::local!(location, MessageLocation);
        MessageLocation::ctor(location);
        let mut hint = call_printer_error_hint::kNone;
        let callsite = RenderCallSite(isolate, source, location, &raw mut hint);
        let mut id = message_template::kNotIterableNoSymbolLoad;
        if hint == call_printer_error_hint::kNone {
            let iterator_symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            return DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<String_, Symbol>(
                    Isolate::factory(isolate),
                    id,
                    callsite,
                    iterator_symbol,
                ),
            );
        }
        id = UpdateErrorTemplate(hint, id);
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                Isolate::factory(isolate),
                id,
                callsite,
            ),
        )
    }

    /// Returns the Exception sentinel.
    pub unsafe fn ThrowSpreadArgError(
        isolate: *mut Isolate,
        id: MessageTemplate,
        object: DirectHandle<Object>,
    ) -> Tagged_Object {
        rt::local!(location, MessageLocation);
        MessageLocation::ctor(location);
        let mut callsite = DirectHandle::<String_>::new();
        if ComputeLocation(isolate, location) {
            let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(
                isolate,
                MessageLocation::shared(location).internal_op_deref_const_a21ff(),
            );
            UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::local!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
            let _reusable_state = rt::guard(reusable_state);
            rt::local!(info, ParseInfo);
            ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
            let _info = rt::guard(info);
            if ParseAny(
                info,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(MessageLocation::shared(location)),
                isolate,
                StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(false),
            ) {
                AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
                rt::local!(printer, CallPrinter);
                CallPrinter::ctor(
                    printer,
                    isolate,
                    SharedFunctionInfo::IsUserJavaScript(
                        MessageLocation::shared(location).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    call_printer_spread_error_in_args_hint::kErrorInArgs,
                );
                let _printer = rt::guard(printer);
                let str_ = CallPrinter::Print_FunctionLiteral_ptr(
                    printer,
                    ParseInfo::literal(info),
                    MessageLocation::start_pos(location),
                );
                callsite = if String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
                    str_
                } else {
                    BuildDefaultCallSite(isolate, object)
                };
                if !CallPrinter::spread_arg(printer).is_null() {
                    // Change the message location to point at the property name.
                    let pos = (*CallPrinter::spread_arg(printer)).base.position();
                    {
                        rt::local!(t_1, MessageLocation);
                        MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                            t_1,
                            MessageLocation::script(location),
                            pos,
                            pos.wrapping_add(1),
                            MessageLocation::shared(location),
                        );
                        *location = *t_1;
                    }
                }
            } else {
                callsite = BuildDefaultCallSite(isolate, object);
            }
        }
        if id == message_template::kSpreadIteratorSymbolNonCallable {
            Isolate::ThrowAt(
                isolate,
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewTypeError(
                    Isolate::factory(isolate),
                    id,
                )),
                location,
            );
        } else {
            Isolate::ThrowAt(
                isolate,
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                    Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_db1dd::<String_>(
                        Isolate::factory(isolate),
                        id,
                        callsite,
                        object,
                    ),
                ),
                location,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
    }

    pub unsafe fn NewCalledNonCallableError(
        isolate: *mut Isolate,
        source: DirectHandle<Object>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location, MessageLocation);
        MessageLocation::ctor(location);
        let mut hint = call_printer_error_hint::kNone;
        let callsite = RenderCallSite(isolate, source, location, &raw mut hint);
        let mut id = message_template::kCalledNonCallable;
        id = UpdateErrorTemplate(hint, id);
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                Isolate::factory(isolate),
                id,
                callsite,
            ),
        )
    }

    pub unsafe fn NewConstructedNonConstructable(
        isolate: *mut Isolate,
        source: DirectHandle<Object>,
    ) -> DirectHandle<JSObject> {
        rt::local!(location, MessageLocation);
        MessageLocation::ctor(location);
        let mut hint = call_printer_error_hint::kNone;
        let callsite = RenderCallSite(isolate, source, location, &raw mut hint);
        let id = message_template::kNotConstructor;
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                Isolate::factory(isolate),
                id,
                callsite,
            ),
        )
    }

    /// Returns the Exception sentinel.
    pub unsafe fn ThrowLoadFromNullOrUndefined(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        key: MaybeDirectHandle<Object>,
    ) -> Tagged_Object {
        let mut maybe_property_name = MaybeDirectHandle::<String_>::new();
        // Try to extract the property name from the given key, if any.
        let mut key_handle = DirectHandle::<Object>::new();
        if key.internal_ToHandle_T_const_282_87837(&raw mut key_handle) {
            if IsString(key_handle.internal_op_deref_const_1a7e3()) {
                maybe_property_name =
                    MaybeDirectHandle::<String_>::new_T_259::<String_>(internal_Cast_T_SourceLocation_520_cef79::<
                        Object,
                        String_,
                    >(
                        key_handle, SourceLocation::CurrentIfDebug()
                    ));
            } else {
                maybe_property_name = Object::NoSideEffectsToMaybeString(isolate, key_handle);
            }
        }
        let mut callsite = DirectHandle::<String_>::new();
        // Inline the RenderCallSite logic here so that we can additionally access the
        // destructuring property.
        let mut location_computed = false;
        let mut is_destructuring = false;
        rt::local!(location, MessageLocation);
        MessageLocation::ctor(location);
        if ComputeLocation(isolate, location) {
            location_computed = true;
            let mut flags = UnoptimizedCompileFlags::ForFunctionCompile(
                isolate,
                MessageLocation::shared(location).internal_op_deref_const_a21ff(),
            );
            UnoptimizedCompileFlags::set_is_reparse(&raw mut flags, true);
            let mut compile_state = UnoptimizedCompileState::new();
            let _compile_state = rt::guard(&raw mut compile_state);
            rt::local!(reusable_state, ReusableUnoptimizedCompileState);
            ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
            let _reusable_state = rt::guard(reusable_state);
            rt::local!(info, ParseInfo);
            ParseInfo::ctor(info, isolate, flags, &raw mut compile_state, reusable_state);
            let _info = rt::guard(info);
            if ParseAny(
                info,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(MessageLocation::shared(location)),
                isolate,
                StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(false),
            ) {
                AstValueFactory::Internalize_Isolate(ParseInfo::ast_value_factory(info), isolate);
                rt::local!(printer, CallPrinter);
                CallPrinter::ctor(
                    printer,
                    isolate,
                    SharedFunctionInfo::IsUserJavaScript(
                        MessageLocation::shared(location).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    call_printer_spread_error_in_args_hint::kNoErrorInArgs,
                );
                let _printer = rt::guard(printer);
                let str_ = CallPrinter::Print_FunctionLiteral_ptr(
                    printer,
                    ParseInfo::literal(info),
                    MessageLocation::start_pos(location),
                );
                let mut pos: i32 = -1;
                is_destructuring = !CallPrinter::destructuring_assignment(printer).is_null();
                if is_destructuring {
                    // If we don't have one yet, try to extract the property name from the
                    // destructuring property in the AST.
                    let destructuring_prop = CallPrinter::destructuring_prop(printer);
                    if maybe_property_name.is_null()
                        && !destructuring_prop.is_null()
                        && Expression::IsPropertyName((*destructuring_prop).base.key())
                    {
                        maybe_property_name = MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                            AstRawString::string(Literal::AsRawPropertyName(AstNode::AsLiteral(
                                (*destructuring_prop).base.key() as *mut AstNode,
                            ))),
                        );
                        // Change the message location to point at the property name.
                        pos = (*(*destructuring_prop).base.key()).base.position();
                    }
                    if maybe_property_name.is_null() {
                        // Change the message location to point at the destructured value.
                        pos = (*Assignment::value(CallPrinter::destructuring_assignment(printer))).base.position();
                    }
                    // If we updated the pos to a valid pos, rewrite the location.
                    if pos != -1 {
                        {
                            rt::local!(t_1, MessageLocation);
                            MessageLocation::ctor_Handle_Script_i32_i32_Handle_SharedFunctionInfo(
                                t_1,
                                MessageLocation::script(location),
                                pos,
                                pos.wrapping_add(1),
                                MessageLocation::shared(location),
                            );
                            *location = *t_1;
                        }
                    }
                }
                if String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
                    callsite = str_;
                }
            }
        }
        if callsite.is_null() {
            callsite = BuildDefaultCallSite(isolate, object);
        }
        let mut property_name = DirectHandle::<String_>::new();
        let error: DirectHandle<JSObject> = if is_destructuring {
            if maybe_property_name.internal_ToHandle_T_const_282_87837(&raw mut property_name) {
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewTypeError_d8f2(
                    Isolate::factory(isolate),
                    message_template::kNonCoercibleWithProperty,
                    property_name,
                    callsite,
                    object,
                ))
            } else {
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                    Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_db1dd::<String_>(
                        Isolate::factory(isolate),
                        message_template::kNonCoercible,
                        callsite,
                        object,
                    ),
                )
            }
        } else if !key.internal_ToHandle_T_const_282_87837(&raw mut key_handle)
            || !maybe_property_name.internal_ToHandle_T_const_282_87837(&raw mut property_name)
        {
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate),
                    message_template::kNonObjectPropertyLoad,
                    object,
                ),
            )
        } else if key_handle
            .internal_op_deref_const_1a7e3()
            .base
            .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).iterator_symbol().base.base.base)
        {
            Self::NewIteratorError(isolate, object)
        } else {
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(
                Factory::NewTypeError_MessageTemplate_DirectHandle_Object_T_1094::<String_>(
                    Isolate::factory(isolate),
                    message_template::kNonObjectPropertyLoadWithProperty,
                    object,
                    property_name,
                ),
            )
        };
        if location_computed {
            Isolate::ThrowAt(isolate, error, location);
        } else {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(error.internal_op_deref_const_6bcd5().base.base),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base)
    }

    /// Returns true if given object has own |error_stack_symbol| property.
    pub unsafe fn HasErrorStackSymbolOwnProperty(isolate: *mut Isolate, object: DirectHandle<JSObject>) -> bool {
        // TODO(v8:5962): consider adding object->IsWasmExceptionPackage() here
        // once it's guaranteed that WasmExceptionPackage has |error_stack_symbol|
        // property.
        let name = DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        if IsJSError_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            return true;
        }
        JSReceiver::HasOwnProperty_DirectHandle_Name(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(object),
            name,
        )
        .FromMaybe(&false)
    }

    /// Gets |error_stack_symbol| property value by looking up the prototype chain.
    pub unsafe fn GetErrorStackProperty(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle<JSReceiver>,
    ) -> ErrorUtils_StackPropertyLookupResult {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(maybe_error_object),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        let result = JSReceiver::GetDataProperty(it, StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true));
        if !LookupIterator::IsFound(it) {
            return ErrorUtils_StackPropertyLookupResult {
                error_stack_symbol_holder: MaybeDirectHandle::<JSObject>::new(),
                error_stack: Handle::<Object>::new_T_172::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            };
        }
        ErrorUtils_StackPropertyLookupResult {
            error_stack_symbol_holder: MaybeDirectHandle::<JSObject>::new_T_259::<JSObject>(
                LookupIterator::GetHolder::<JSObject>(it),
            ),
            error_stack: result,
        }
    }

    pub unsafe fn GetFormattedStack(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle<JSObject>,
    ) -> MaybeDirectHandle<Object> {
        if IsAccessCheckNeeded_Tagged_HeapObject(maybe_error_object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                maybe_error_object,
            )
        {
            if Isolate::ReportFailedAccessCheck(isolate, maybe_error_object).IsEmpty() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let lookup =
            Self::GetErrorStackProperty(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(maybe_error_object));
        if IsErrorStackData(lookup.error_stack.internal_op_deref_const_2e33d()) {
            let error_stack_data = internal_Cast_T_SourceLocation_520_d4b93::<Object, ErrorStackData>(
                lookup.error_stack,
                SourceLocation::CurrentIfDebug(),
            );
            if ErrorStackData::HasFormattedStack(error_stack_data.internal_op_arrow_const_e867b().op_arrow()) {
                return MaybeDirectHandle::<Object>::new_T_259::<JSAny>(
                    internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
                        ErrorStackData::formatted_stack(error_stack_data.internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                );
            }
            let error_object = lookup.error_stack_symbol_holder.ToHandleChecked();
            let expanded = CallSiteInfo::ExpandDeferredFrames(
                isolate,
                internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                    ErrorStackData::raw_data_for_call_site_infos(
                        error_stack_data.internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    isolate,
                ),
            );
            let mut formatted_stack = DirectHandle::<Object>::new();
            if !Self::FormatStackTrace(
                isolate,
                error_object,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<FixedArray>(expanded),
            )
            .internal_To_T_const_289_76f8d::<Object>(&raw mut formatted_stack)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            ErrorStackData::set_formatted_stack(
                error_stack_data.internal_op_arrow_const_e867b().op_arrow(),
                internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                    formatted_stack.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(formatted_stack);
        }
        if IsFixedArray(lookup.error_stack.internal_op_deref_const_2e33d()) {
            let error_object = lookup.error_stack_symbol_holder.ToHandleChecked();
            let expanded = CallSiteInfo::ExpandDeferredFrames(
                isolate,
                internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                        lookup.error_stack.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
            let mut formatted_stack = DirectHandle::<Object>::new();
            if !Self::FormatStackTrace(
                isolate,
                error_object,
                DirectHandle::<Object>::internal_new_T_674_84c5b::<FixedArray>(expanded),
            )
            .internal_To_T_const_289_76f8d::<Object>(&raw mut formatted_stack)
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(error_object),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                formatted_stack,
                store_origin::kMaybeKeyed,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            )
            .IsEmpty()
            {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(formatted_stack);
        }
        MaybeDirectHandle::<Object>::new_T_263::<Object>(lookup.error_stack)
    }

    pub unsafe fn SetFormattedStack(
        isolate: *mut Isolate,
        maybe_error_object: DirectHandle<JSObject>,
        formatted_stack: DirectHandle<JSAny>,
    ) {
        if IsAccessCheckNeeded_Tagged_HeapObject(maybe_error_object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                isolate,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
                maybe_error_object,
            )
        {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeDirectHandle<Object>>(
                    &mut Isolate::ReportFailedAccessCheck(isolate, maybe_error_object),
                )];
            }
            return;
        }
        let lookup =
            Self::GetErrorStackProperty(isolate, DirectHandle::<JSReceiver>::new_T_669::<JSObject>(maybe_error_object));
        let mut error_object = DirectHandle::<JSObject>::new();
        // Do nothing in case |maybe_error_object| is not an Error, i.e. its
        // prototype doesn't contain objects with |error_stack_symbol| property.
        if !lookup.error_stack_symbol_holder.internal_ToHandle_T_const_282_87837(&raw mut error_object) {
            return;
        }
        if IsErrorStackData(lookup.error_stack.internal_op_deref_const_2e33d()) {
            let error_stack_data = internal_Cast_T_SourceLocation_520_d4b93::<Object, ErrorStackData>(
                lookup.error_stack,
                SourceLocation::CurrentIfDebug(),
            );
            ErrorStackData::set_formatted_stack(
                error_stack_data.internal_op_arrow_const_e867b().op_arrow(),
                formatted_stack.internal_op_deref_const_8c205(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Object::SetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(error_object),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                    FactoryBase::<Factory>::internal_error_stack_symbol_b1c15(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::new_T_669::<JSAny>(formatted_stack),
                store_origin::kMaybeKeyed,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
            )
            .Check();
        }
    }

    /// Collects the stack trace and installs the stack property accessors.
    pub unsafe fn CaptureStackTrace(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        mode: FrameSkipMode,
        caller: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let factory = Isolate::factory(isolate);
        let name = Handle::<Name>::new_T_172::<InternalizedString>(
            FactoryBase::<Factory>::internal_stack_string_9ad1f(factory as *mut FactoryBase<Factory>),
        );
        // Explicitly check for frozen objects to simplify things since we need to
        // add both "stack" and "error_stack_symbol" properties in one go.
        if !JSObject::IsExtensible(isolate, object) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Name>(
                        Isolate::factory(isolate_2),
                        message_template::kDefineDisallowed,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // Add the stack accessors.
        let mut desc = PropertyDescriptor::new();
        PropertyDescriptor::set_enumerable(&raw mut desc, false);
        PropertyDescriptor::set_configurable(&raw mut desc, true);
        PropertyDescriptor::set_get(
            &raw mut desc,
            DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<FunctionTemplateInfo>(
                Factory::error_stack_getter_fun_template(factory),
            ),
        );
        PropertyDescriptor::set_set(
            &raw mut desc,
            DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<FunctionTemplateInfo>(
                Factory::error_stack_setter_fun_template(factory),
            ),
        );
        let success = JSReceiver::DefineOwnProperty(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(object),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(name),
            &raw mut desc,
            v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        );
        if success.v8_IsEmpty_const_ccf13() {
            return MaybeHandle::<Object>::new();
        }
        // Collect the stack trace and store it in |object|'s private
        // "error_stack_symbol" property.
        if Isolate::CaptureAndSetErrorStack(isolate, object, mode, caller).IsEmpty() {
            return MaybeHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeHandle::<Object>::new_T_39::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageLocation {
    pub script_: Handle<Script>,
    pub start_pos_: i32,
    pub end_pos_: i32,
    pub bytecode_offset_: i32,
    pub shared_: Handle<SharedFunctionInfo>,
}

impl MessageLocation {
    #[inline]
    pub unsafe fn script(this: *const Self) -> Handle<Script> { (*this).script_ }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*this).start_pos_ }

    #[inline]
    pub unsafe fn end_pos(this: *const Self) -> i32 { (*this).end_pos_ }

    #[inline]
    pub unsafe fn bytecode_offset(this: *const Self) -> i32 { (*this).bytecode_offset_ }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared_ }
}

/// Determines how stack trace collection skips frames.
pub type FrameSkipMode = u32;
/// Unconditionally skips the first frame. Used e.g. when the Error constructor
/// is called, in which case the first frame is always a BUILTIN_EXIT frame.
pub const SKIP_FIRST: FrameSkipMode = 0;
/// Skip all frames until a specified caller function is seen.
pub const SKIP_UNTIL_SEEN: FrameSkipMode = 1;
pub const SKIP_NONE: FrameSkipMode = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorUtils {
    pub _empty: u8,
}

/// |kDisabled| is useful when you don't need the stack information at all, for
/// example when creating a deserialized error.
pub type ErrorUtils_StackTraceCollection = i32;
pub mod error_utils_stack_trace_collection {
    pub const kEnabled: i32 = 0;
    pub const kDisabled: i32 = 1;
}

pub type ErrorUtils_ToStringMessageSource = i32;
pub mod error_utils_to_string_message_source {
    pub const kPreferOriginalMessage: i32 = 0;
    pub const kCurrentMessageProperty: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorUtils_StackPropertyLookupResult {
    /// The holder of the |error_stack_symbol| or empty handle.
    pub error_stack_symbol_holder: MaybeDirectHandle<JSObject>,
    /// The value of the |error_stack_symbol| property or |undefined_value|.
    pub error_stack: Handle<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageFormatter {
    pub _empty: u8,
}

/// A message handler is a convenience interface for accessing the list
/// of message listeners registered in an environment
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageHandler {
    pub _empty: u8,
}
