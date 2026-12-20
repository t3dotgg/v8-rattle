// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-message.cc, src/inspector/v8-console-message.h

use crate::gen_::src::inspector::protocol::Console::{
    ConsoleMessage, ConsoleMessage_ConsoleMessageBuilder, ConsoleMessage_LevelEnum_Debug,
    ConsoleMessage_LevelEnum_Error, ConsoleMessage_LevelEnum_Info, ConsoleMessage_LevelEnum_Log,
    ConsoleMessage_LevelEnum_Warning, ConsoleMessage_SourceEnum_ConsoleApi, Frontend,
};
use crate::gen_::src::inspector::protocol::Protocol::StringValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    Assert, Clear, Count, Debug, Dir, Dirxml, EndGroup, Error, ExceptionDetails,
    ExceptionDetails_ExceptionDetailsBuilder, Info, Log, RemoteObject, RemoteObject_RemoteObjectBuilder,
    RemoteObject_TypeEnum_String_, StartGroup, StartGroupCollapsed, Table, TimeEnd, Trace, Warning,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{StringView, V8InspectorClient_vtable, V8StackTrace};
use crate::include::v8_internal::WrappedIterator_6f49;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_primitive::{BigInt, Boolean, Number, String_, Symbol};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, StringObject, SymbolObject};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_StackTrace_d8333, make_unique_T_712, unique_ptr_ConsoleMessage,
    unique_ptr_DictionaryValue, unique_ptr_ExceptionDetails, unique_ptr_V8ConsoleMessage, unique_ptr_V8StackTraceImpl,
    unique_ptr_Value, unique_ptr_vector_unique_ptr_RemoteObject,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ScriptOrigin_1, __optional_move_base_String16_0,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_iterator_2192, __tree_iterator_9e58, __tree_iterator_e942,
    __tree_node_1ad7,
};
use crate::lib::__utility::pair::{pair, pair_const_pair_i32_String16_f64, pair_const_pair_i32_String16_i32};
use crate::lib::__vector::vector::{vector_V8StackFrame, vector_shared_ptr_Global_Value, vector_unique_ptr_RemoteObject};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_i32_PerContextData, map_pair_i32_String16_f64,
    map_pair_i32_String16_i32,
};
use crate::lib::set::set_String16;
use crate::lib::span::span_const_Local_Value;
use crate::opaque::{__value_type_pair_i32_String16_f64, __value_type_pair_i32_String16_i32};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_Global_Value_5f29;
use crate::src::copies::lib::__utility::pair::make_pair_i32_ref_String16_ref;
use crate::src::debug::debug_interface::{EstimatedValueSize, GetScriptOrigin, PostponeInterruptsScope};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{toProtocolString, toString16, toStringView};
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;

pub unsafe fn consoleAPITypeValue(ret: *mut String16, type_: ConsoleAPIType) {
    match type_ {
        console_api_type::kLog => {
            String16::ctor_i8_ptr(ret, *Log.p());
            return;
        }
        console_api_type::kDebug => {
            String16::ctor_i8_ptr(ret, *Debug.p());
            return;
        }
        console_api_type::kInfo => {
            String16::ctor_i8_ptr(ret, *Info.p());
            return;
        }
        console_api_type::kError => {
            String16::ctor_i8_ptr(ret, *Error.p());
            return;
        }
        console_api_type::kWarning => {
            String16::ctor_i8_ptr(ret, *Warning.p());
            return;
        }
        console_api_type::kClear => {
            String16::ctor_i8_ptr(ret, *Clear.p());
            return;
        }
        console_api_type::kDir => {
            String16::ctor_i8_ptr(ret, *Dir.p());
            return;
        }
        console_api_type::kDirXML => {
            String16::ctor_i8_ptr(ret, *Dirxml.p());
            return;
        }
        console_api_type::kTable => {
            String16::ctor_i8_ptr(ret, *Table.p());
            return;
        }
        console_api_type::kTrace => {
            String16::ctor_i8_ptr(ret, *Trace.p());
            return;
        }
        console_api_type::kStartGroup => {
            String16::ctor_i8_ptr(ret, *StartGroup.p());
            return;
        }
        console_api_type::kStartGroupCollapsed => {
            String16::ctor_i8_ptr(ret, *StartGroupCollapsed.p());
            return;
        }
        console_api_type::kEndGroup => {
            String16::ctor_i8_ptr(ret, *EndGroup.p());
            return;
        }
        console_api_type::kAssert => {
            String16::ctor_i8_ptr(ret, *Assert.p());
            return;
        }
        console_api_type::kTimeEnd => {
            String16::ctor_i8_ptr(ret, *TimeEnd.p());
            return;
        }
        console_api_type::kCount => {
            String16::ctor_i8_ptr(ret, *Count.p());
            return;
        }
        _ => {}
    }
    String16::ctor_i8_ptr(ret, *Log.p());
}

pub static kGlobalConsoleMessageHandleLabel: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"DevTools console"));

pub const maxConsoleMessageCount: u32 = 1000;

pub const maxConsoleMessageV8Size: i32 = 10 * 1024 * 1024;

pub const maxArrayItemsLimit: u32 = 10000;

pub const maxStackDepthLimit: u32 = 32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ValueStringBuilder {
    pub m_arrayLimit: u32,
    pub m_isolate: *mut Isolate,
    pub m_builder: String16Builder,
    pub m_visitedArrays: LocalVector<Array>,
    pub m_tryCatch: TryCatch,
    pub m_context: Local<Context>,
}

impl rt::Destroy for V8ValueStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ValueStringBuilder) { V8ValueStringBuilder::dtor(this) }
}

impl V8ValueStringBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TryCatch::dtor(&raw mut (*this).m_tryCatch);
        LocalVector::<Array>::dtor(&raw mut (*this).m_visitedArrays);
        String16Builder::dtor(&raw mut (*this).m_builder);
    }

    #[inline]
    pub unsafe fn toString_Local_Value(ret: *mut String16, value: Local<Value>, context: Local<Context>) {
        rt::local!(builder, Self);
        Self::ctor(builder, context);
        let _builder = rt::guard(builder);
        if !Self::append_Local_Value(builder, value, 0) {
            String16::ctor(ret);
            return;
        }
        Self::toString(ret, builder);
    }
}

pub type V8ValueStringBuilder_Enum = u32;
impl V8ValueStringBuilder {
    pub const IgnoreNull: V8ValueStringBuilder_Enum = 1 << 0;
    pub const IgnoreUndefined: V8ValueStringBuilder_Enum = 1 << 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, context: Local<Context>) {
        (*this).m_arrayLimit = maxArrayItemsLimit;
        (*this).m_isolate = Isolate::GetCurrent();
        String16Builder::ctor(&raw mut (*this).m_builder);
        (*this).m_visitedArrays = LocalVector::<Array>::new(Isolate::GetCurrent());
        TryCatch::ctor(&raw mut (*this).m_tryCatch, Isolate::GetCurrent());
        (*this).m_context = context;
    }

    #[inline]
    pub unsafe fn append_Local_Value(this: *mut Self, mut value: Local<Value>, ignoreOptions: u32) -> bool {
        if value.base.base.IsEmpty() {
            return true;
        }
        if (ignoreOptions & Self::IgnoreNull) != 0 && Value::IsNull(Local::<Value>::op_arrow(&raw const value)) {
            return true;
        }
        if (ignoreOptions & Self::IgnoreUndefined) != 0
            && Value::IsUndefined(Local::<Value>::op_arrow(&raw const value))
        {
            return true;
        }
        if Value::IsBigIntObject(Local::<Value>::op_arrow(&raw const value)) {
            value = Local::<Value>::new_T_373::<BigInt>(BigIntObject::ValueOf(Local::<BigIntObject>::op_arrow(
                &value.v8_As_const_432_fa655::<BigIntObject>(),
            )));
        } else if Value::IsBooleanObject(Local::<Value>::op_arrow(&raw const value)) {
            value = Local::<Value>::new_T_373::<Boolean>(Boolean::New(
                (*this).m_isolate,
                BooleanObject::ValueOf(Local::<BooleanObject>::op_arrow(
                    &value.v8_As_const_432_fa655::<BooleanObject>(),
                )),
            ));
        } else if Value::IsNumberObject(Local::<Value>::op_arrow(&raw const value)) {
            value = Local::<Value>::new_T_373::<Number>(Number::New(
                (*this).m_isolate,
                NumberObject::ValueOf(Local::<NumberObject>::op_arrow(&value.v8_As_const_432_fa655::<NumberObject>())),
            ));
        } else if Value::IsStringObject(Local::<Value>::op_arrow(&raw const value)) {
            value = Local::<Value>::new_T_373::<String_>(StringObject::ValueOf(Local::<StringObject>::op_arrow(
                &value.v8_As_const_432_fa655::<StringObject>(),
            )));
        } else if Value::IsSymbolObject(Local::<Value>::op_arrow(&raw const value)) {
            value = Local::<Value>::new_T_373::<Symbol>(SymbolObject::ValueOf(Local::<SymbolObject>::op_arrow(
                &value.v8_As_const_432_fa655::<SymbolObject>(),
            )));
        }
        if Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
            return Self::append_Local_String_(this, value.v8_As_const_432_fa655::<String_>());
        }
        if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value)) {
            return Self::append_Local_BigInt(this, value.v8_As_const_432_fa655::<BigInt>());
        }
        if Value::IsSymbol(Local::<Value>::op_arrow(&raw const value)) {
            return Self::append_Local_Symbol(this, value.v8_As_const_432_fa655::<Symbol>());
        }
        if Value::IsArray(Local::<Value>::op_arrow(&raw const value)) {
            return Self::append(this, value.v8_As_const_432_fa655::<Array>());
        }
        if Value::IsProxy(Local::<Value>::op_arrow(&raw const value)) {
            {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), c"[object Proxy]".as_ptr());
                String16Builder::append_String16_ref(&raw mut (*this).m_builder, t_1.live());
            }
            return true;
        }
        if Value::IsObject(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsDate(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsFunction(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsNativeError(Local::<Value>::op_arrow(&raw const value))
            && !Value::IsRegExp(Local::<Value>::op_arrow(&raw const value))
        {
            let object = value.v8_As_const_432_fa655::<Object>();
            let mut stringValue = Local::<String_>::new();
            if MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
                &Object::ObjectProtoToString(Local::<Object>::op_arrow(&raw const object), (*this).m_context),
                &raw mut stringValue,
            ) {
                return Self::append_Local_String_(this, stringValue);
            }
            if TryCatch::HasTerminated(&raw const (*this).m_tryCatch) {
                return false;
            }
        }
        let mut stringValue = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &Value::ToString(Local::<Value>::op_arrow(&raw const value), (*this).m_context),
            &raw mut stringValue,
        ) {
            return false;
        }
        Self::append_Local_String_(this, stringValue)
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, array: Local<Array>) -> bool {
        let mut begin_1 = LocalVector::<Array>::begin(&raw mut (*this).m_visitedArrays);
        let end_1 = LocalVector::<Array>::end(&raw mut (*this).m_visitedArrays);
        while !WrappedIterator_6f49::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
            let it = begin_1.internal_op_deref_const_f1dff() as *const Local<Array>;
            if Local::<Array>::op_eq::<Array>(it, &raw const array) {
                return true;
            }
            WrappedIterator_6f49::internal_op_inc_44c09(&raw mut begin_1);
        }
        let length = Array::Length(Local::<Array>::op_arrow(&raw const array));
        if length > (*this).m_arrayLimit {
            return false;
        }
        if LocalVector::<Array>::size(&raw const (*this).m_visitedArrays) > maxStackDepthLimit as usize {
            return false;
        }
        let mut result = true;
        (*this).m_arrayLimit = (*this).m_arrayLimit.wrapping_sub(length);
        LocalVector::<Array>::push_back(&raw mut (*this).m_visitedArrays, array);
        for i in 0..length {
            if i != 0 {
                String16Builder::append(&raw mut (*this).m_builder, b',' as i8);
            }
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get(Local::<Array>::op_arrow(&raw const array) as *mut Object, (*this).m_context, i),
                &raw mut value,
            ) {
                if TryCatch::HasTerminated(&raw const (*this).m_tryCatch) {
                    result = false;
                    break;
                }
                continue;
            }
            if !Self::append_Local_Value(this, value, Self::IgnoreNull | Self::IgnoreUndefined)
                || TryCatch::HasTerminated(&raw const (*this).m_tryCatch)
            {
                result = false;
                break;
            }
        }
        LocalVector::<Array>::pop_back(&raw mut (*this).m_visitedArrays);
        result
    }

    #[inline]
    pub unsafe fn append_Local_Symbol(this: *mut Self, symbol: Local<Symbol>) -> bool {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"Symbol(".as_ptr());
            String16Builder::append_String16_ref(&raw mut (*this).m_builder, t_1.live());
        }
        let result = Self::append_Local_Value(
            this,
            Symbol::Description(Local::<Symbol>::op_arrow(&raw const symbol), (*this).m_isolate),
            Self::IgnoreUndefined,
        );
        String16Builder::append(&raw mut (*this).m_builder, b')' as i8);
        result
    }

    #[inline]
    pub unsafe fn append_Local_BigInt(this: *mut Self, bigint: Local<BigInt>) -> bool {
        let mut bigint_string = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &Value::ToString(Local::<BigInt>::op_arrow(&raw const bigint) as *const Value, (*this).m_context),
            &raw mut bigint_string,
        ) {
            return false;
        }
        let result = Self::append_Local_String_(this, bigint_string);
        if TryCatch::HasCaught(&raw const (*this).m_tryCatch) {
            return false;
        }
        String16Builder::append(&raw mut (*this).m_builder, b'n' as i8);
        result
    }

    #[inline]
    pub unsafe fn append_Local_String_(this: *mut Self, string: Local<String_>) -> bool {
        if TryCatch::HasCaught(&raw const (*this).m_tryCatch) {
            return false;
        }
        if !string.base.base.IsEmpty() {
            {
                rt::temp!(t_1, String16);
                toProtocolString(t_1.p(), (*this).m_isolate, string);
                String16Builder::append_String16_ref(&raw mut (*this).m_builder, t_1.live());
            }
        }
        true
    }

    #[inline]
    pub unsafe fn toString(ret: *mut String16, this: *mut Self) {
        if TryCatch::HasCaught(&raw const (*this).m_tryCatch) {
            String16::ctor(ret);
            return;
        }
        String16Builder::toString(ret, &raw mut (*this).m_builder);
    }
}

impl V8ConsoleMessage {
    pub unsafe fn ctor_V8MessageOrigin(
        this: *mut Self,
        origin: V8MessageOrigin,
        timestamp: f64,
        message: *const String16,
    ) {
        (*this).m_origin = origin;
        (*this).m_timestamp = timestamp;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_message, message);
        String16::ctor(&raw mut (*this).m_url);
        (*this).m_lineNumber = 0;
        (*this).m_columnNumber = 0;
        (*this).m_stackTrace = shared_ptr::<V8StackTraceImpl, *mut V8StackTraceImpl>::__Cr_new_2f63b();
        (*this).m_scriptId = 0;
        (*this).m_contextId = 0;
        (*this).m_type = console_api_type::kLog;
        (*this).m_exceptionId = 0;
        (*this).m_revokedExceptionId = 0;
        (*this).m_v8Size = 0;
        (*this).m_arguments = vector_shared_ptr_Global_Value::new();
        String16::ctor(&raw mut (*this).m_detailedMessage);
        String16::ctor(&raw mut (*this).m_consoleContext);
    }

    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).m_consoleContext);
        String16::dtor(&raw mut (*this).m_detailedMessage);
        vector_shared_ptr_Global_Value::__Cr_dtor_9a447(&raw mut (*this).m_arguments);
        shared_ptr::<V8StackTraceImpl, *mut V8StackTraceImpl>::dtor(&raw mut (*this).m_stackTrace);
        String16::dtor(&raw mut (*this).m_url);
        String16::dtor(&raw mut (*this).m_message);
    }

    pub unsafe fn setLocation(
        this: *mut Self,
        url: *const String16,
        lineNumber: u32,
        columnNumber: u32,
        mut stackTrace: unique_ptr_V8StackTraceImpl,
        scriptId: i32,
    ) {
        let _stackTrace = rt::guard(&raw mut stackTrace);
        let dataURIPrefix: *const i8 = c"data:".as_ptr();
        if {
            rt::temp!(t_1, String16);
            rt::temp!(t_2, String16);
            String16::substring(t_1.p(), url, 0, rt::strlen(dataURIPrefix));
            String16::op_eq(t_1.live(), {
                String16::ctor_i8_ptr(t_2.p(), dataURIPrefix);
                t_2.live()
            })
        } {
            {
                rt::temp!(t_3, String16);
                String16::ctor(t_3.p());
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_url, t_3.live());
            }
        } else {
            String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_url, url);
        }
        (*this).m_lineNumber = lineNumber;
        (*this).m_columnNumber = columnNumber;
        shared_ptr::<V8StackTraceImpl, *mut V8StackTraceImpl>::op_assign_V8StackTraceImpl_91af(
            &raw mut (*this).m_stackTrace,
            &raw mut stackTrace,
        );
        (*this).m_scriptId = scriptId;
        if {
            rt::temp!(t_4, vector_V8StackFrame);
            (*this).m_scriptId == 0
                && (*this).m_stackTrace.__Cr_to_bool_const_8afed()
                && !vector_V8StackFrame::empty({
                    let this_5 = (*this).m_stackTrace.op_arrow() as *const V8StackTraceImpl;
                    V8StackTraceImpl::frames(t_4.p(), this_5);
                    t_4.live()
                })
        } {
            {
                rt::temp!(t_6, vector_V8StackFrame);
                let this_7 = (*this).m_stackTrace.op_arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::frames(t_6.p(), this_7);
                (*this).m_scriptId = (*vector_V8StackFrame::op_index(t_6.live(), 0)).scriptId;
            }
        }
    }

    pub unsafe fn reportToFrontend(this: *const Self, frontend: *mut Frontend) {
        rt::local!(level_, String16);
        String16::ctor_i8_ptr(level_, *ConsoleMessage_LevelEnum_Log.p());
        let _level = rt::guard(level_);
        if (*this).m_type == console_api_type::kDebug
            || (*this).m_type == console_api_type::kCount
            || (*this).m_type == console_api_type::kTimeEnd
        {
            {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), *ConsoleMessage_LevelEnum_Debug.p());
                String16::v8_inspector_op_assign_String16_ref_3cee2(level_, t_1.live());
            }
        } else if (*this).m_type == console_api_type::kError || (*this).m_type == console_api_type::kAssert {
            {
                rt::temp!(t_2, String16);
                String16::ctor_i8_ptr(t_2.p(), *ConsoleMessage_LevelEnum_Error.p());
                String16::v8_inspector_op_assign_String16_ref_3cee2(level_, t_2.live());
            }
        } else if (*this).m_type == console_api_type::kWarning {
            {
                rt::temp!(t_3, String16);
                String16::ctor_i8_ptr(t_3.p(), *ConsoleMessage_LevelEnum_Warning.p());
                String16::v8_inspector_op_assign_String16_ref_3cee2(level_, t_3.live());
            }
        } else if (*this).m_type == console_api_type::kInfo {
            {
                rt::temp!(t_4, String16);
                String16::ctor_i8_ptr(t_4.p(), *ConsoleMessage_LevelEnum_Info.p());
                String16::v8_inspector_op_assign_String16_ref_3cee2(level_, t_4.live());
            }
        }
        let mut result: unique_ptr_ConsoleMessage = {
            rt::temp!(t_6, ConsoleMessage_ConsoleMessageBuilder<0>);
            rt::temp!(t_5, String16);
            *t_6.p() = ConsoleMessage::create();
            ConsoleMessage_ConsoleMessageBuilder::<14>::build(ConsoleMessage_ConsoleMessageBuilder::<6>::setText(
                ConsoleMessage_ConsoleMessageBuilder::<2>::setLevel(
                    ConsoleMessage_ConsoleMessageBuilder::<0>::setSource(t_6.live(), {
                        String16::ctor_i8_ptr(t_5.p(), *ConsoleMessage_SourceEnum_ConsoleApi.p());
                        t_5.live()
                    }),
                    level_,
                ),
                &raw const (*this).m_message,
            ))
        };
        let _result = rt::guard(&raw mut result);
        if (*this).m_lineNumber != 0 {
            ConsoleMessage::setLine(result.op_arrow(), (*this).m_lineNumber as i32);
        }
        if (*this).m_columnNumber != 0 {
            ConsoleMessage::setColumn(result.op_arrow(), (*this).m_columnNumber as i32);
        }
        if !String16::isEmpty(&raw const (*this).m_url) {
            ConsoleMessage::setUrl(result.op_arrow(), &raw const (*this).m_url);
        }
        Frontend::messageAdded(frontend, unique_ptr_ConsoleMessage::new(&raw mut result));
    }

    pub unsafe fn wrapArguments(
        this: *const Self,
        session: *mut V8InspectorSessionImpl,
        generatePreview: bool,
    ) -> unique_ptr_vector_unique_ptr_RemoteObject {
        let inspector = V8InspectorSessionImpl::inspector(session);
        let contextGroupId = V8InspectorSessionImpl::contextGroupId(session);
        let contextId = (*this).m_contextId;
        if vector_shared_ptr_Global_Value::empty(&raw const (*this).m_arguments) || contextId == 0 {
            return unique_ptr_vector_unique_ptr_RemoteObject::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut inspectedContext = V8InspectorImpl::getContext_i32(inspector, contextGroupId, contextId);
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if !inspectedContext.__Cr_to_bool_const_8afed() {
            return unique_ptr_vector_unique_ptr_RemoteObject::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let isolate = InspectedContext::isolate(inspectedContext.op_arrow());
        // Wrapping the arguments can run JavaScript (i.e. getters while building
        // previews or custom formatters), which might terminate execution. Don't
        // call into V8 anymore in that case, since the next V8 API call would clear
        // the pending termination exception.
        if Isolate::IsExecutionTerminating(isolate) {
            return unique_ptr_vector_unique_ptr_RemoteObject::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = InspectedContext::context(inspectedContext.op_arrow());
        let mut args = make_unique_T_712::<vector_unique_ptr_RemoteObject>(vector_unique_ptr_RemoteObject::new());
        let _args = rt::guard(&raw mut args);
        let value = PersistentBase::<Value>::Get(
            (*vector_shared_ptr_Global_Value::op_index_const(&raw const (*this).m_arguments, 0)).op_arrow()
                as *const PersistentBase<Value>,
            isolate,
        );
        if Value::IsObject(Local::<Value>::op_arrow(&raw const value))
            && (*this).m_type == console_api_type::kTable
            && generatePreview
        {
            let mut columns = MaybeLocal::<Array>::new();
            if vector_shared_ptr_Global_Value::size(&raw const (*this).m_arguments) > 1 {
                let secondArgument = PersistentBase::<Value>::Get(
                    (*vector_shared_ptr_Global_Value::op_index_const(&raw const (*this).m_arguments, 1)).op_arrow()
                        as *const PersistentBase<Value>,
                    isolate,
                );
                if Value::IsArray(Local::<Value>::op_arrow(&raw const secondArgument)) {
                    columns = MaybeLocal::<Array>::v8_new_T_741_65e77(secondArgument.v8_As_const_432_fa655::<Array>());
                } else if Value::IsString(Local::<Value>::op_arrow(&raw const secondArgument)) {
                    rt::local!(tryCatch, TryCatch);
                    TryCatch::ctor(tryCatch, isolate);
                    let _tryCatch = rt::guard(tryCatch);
                    let array = Array::New(isolate, 0);
                    if Object::Set(
                        Local::<Array>::op_arrow(&raw const array) as *mut Object,
                        context,
                        0,
                        secondArgument,
                    )
                    .v8_IsJust_const_90e4f()
                    {
                        columns = MaybeLocal::<Array>::v8_new_T_741_65e77(array);
                    }
                    if TryCatch::HasTerminated(tryCatch) {
                        return unique_ptr_vector_unique_ptr_RemoteObject::new_mutrtcvoid(std::ptr::null_mut::<
                            rt::c_void,
                        >());
                    }
                }
            }
            let mut wrapped =
                V8InspectorSessionImpl::wrapTable(session, context, value.v8_As_const_432_fa655::<Object>(), columns);
            let _wrapped = rt::guard(&raw mut wrapped);
            shared_ptr::<InspectedContext, *mut InspectedContext>::__Cr_op_assign_T_9eac1(
                &raw mut inspectedContext,
                &mut rt::scoped(V8InspectorImpl::getContext_i32(inspector, contextGroupId, contextId)).0,
            );
            if !inspectedContext.__Cr_to_bool_const_8afed() {
                return unique_ptr_vector_unique_ptr_RemoteObject::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if wrapped.to_bool() {
                vector_unique_ptr_RemoteObject::__Cr_emplace_back_T_1091_e9251(args.op_arrow(), &raw mut wrapped);
            } else {
                unique_ptr_vector_unique_ptr_RemoteObject::__Cr_op_assign_mutrtcvoid_86434(
                    &raw mut args,
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        } else {
            let mut i: usize = 0;
            while i < vector_shared_ptr_Global_Value::size(&raw const (*this).m_arguments) {
                {
                    let mut wrapped: __Cr_unique_ptr_RemoteObject_46b3c = {
                        rt::temp!(t_1, String16);
                        V8InspectorSessionImpl::wrapObject_String16_ref(
                            session,
                            context,
                            PersistentBase::<Value>::Get(
                                (*vector_shared_ptr_Global_Value::op_index_const(&raw const (*this).m_arguments, i))
                                    .op_arrow() as *const PersistentBase<Value>,
                                isolate,
                            ),
                            {
                                String16::ctor_i8_ptr(t_1.p(), c"console".as_ptr());
                                t_1.live()
                            },
                            generatePreview,
                        )
                    };
                    let _wrapped_2 = rt::guard(&raw mut wrapped);
                    shared_ptr::<InspectedContext, *mut InspectedContext>::__Cr_op_assign_T_9eac1(
                        &raw mut inspectedContext,
                        &mut rt::scoped(V8InspectorImpl::getContext_i32(inspector, contextGroupId, contextId)).0,
                    );
                    if !inspectedContext.__Cr_to_bool_const_8afed() {
                        return unique_ptr_vector_unique_ptr_RemoteObject::new_mutrtcvoid(std::ptr::null_mut::<
                            rt::c_void,
                        >());
                    }
                    if !wrapped.to_bool() {
                        unique_ptr_vector_unique_ptr_RemoteObject::__Cr_op_assign_mutrtcvoid_86434(
                            &raw mut args,
                            std::ptr::null_mut::<rt::c_void>(),
                        );
                        break;
                    }
                    vector_unique_ptr_RemoteObject::__Cr_emplace_back_T_1091_e9251(args.op_arrow(), &raw mut wrapped);
                }
                i = i.wrapping_add(1);
            }
        }
        unique_ptr_vector_unique_ptr_RemoteObject::new(&raw mut args)
    }

    pub unsafe fn reportToFrontend_V8InspectorSessionImpl_ptr(
        this: *const Self,
        frontend: *mut crate::gen_::src::inspector::protocol::Runtime::Frontend,
        session: *mut V8InspectorSessionImpl,
        generatePreview: bool,
    ) {
        let contextGroupId = V8InspectorSessionImpl::contextGroupId(session);
        let inspector = V8InspectorSessionImpl::inspector(session);
        // Protect against reentrant debugger calls via interrupts.
        rt::local!(no_interrupts, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(no_interrupts, V8InspectorImpl::isolate(inspector));
        let _no_interrupts = rt::guard(no_interrupts);
        let storage = V8InspectorImpl::consoleMessageStorage(inspector, contextGroupId);
        if storage.is_null() {
            return;
        }
        let storageId = V8ConsoleMessageStorage::id(storage);
        if (*this).m_origin == v8_message_origin::kException {
            let _scope = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
            let mut maybeScriptOrigin = GetScriptOrigin(V8InspectorImpl::isolate(inspector), (*this).m_scriptId);
            let isSharedCrossOrigin: bool =
                if __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_to_bool_const_f2ef7(
                    &raw const maybeScriptOrigin,
                ) {
                    ScriptOrigin::Options(
                        __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_op_arrow_27cff(
                            &raw mut maybeScriptOrigin,
                        ),
                    )
                    .IsSharedCrossOrigin()
                } else {
                    false
                };
            let mut exception: __Cr_unique_ptr_RemoteObject_46b3c = if isSharedCrossOrigin {
                Self::wrapException(this, session, generatePreview)
            } else {
                __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            };
            let _exception = rt::guard(&raw mut exception);
            let includeException = isSharedCrossOrigin && exception.to_bool();
            let mut exceptionDetails = ExceptionDetails_ExceptionDetailsBuilder::<30>::build(
                ExceptionDetails_ExceptionDetailsBuilder::<14>::setColumnNumber(
                    ExceptionDetails_ExceptionDetailsBuilder::<6>::setLineNumber(
                        ExceptionDetails_ExceptionDetailsBuilder::<2>::setText(
                            ExceptionDetails_ExceptionDetailsBuilder::<0>::setExceptionId(
                                &mut rt::scoped(ExceptionDetails::create()).0,
                                (*this).m_exceptionId as i32,
                            ),
                            if includeException {
                                &raw const (*this).m_message
                            } else if String16::length(&raw const (*this).m_detailedMessage) != 0 {
                                &raw const (*this).m_detailedMessage
                            } else {
                                &raw const (*this).m_message
                            },
                        ),
                        if (*this).m_lineNumber != 0 { (*this).m_lineNumber.wrapping_sub(1) } else { 0u32 } as i32,
                    ),
                    if (*this).m_columnNumber != 0 { (*this).m_columnNumber.wrapping_sub(1) } else { 0u32 } as i32,
                ),
            );
            let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
            if (*this).m_scriptId != 0 {
                {
                    rt::temp!(t_1, String16);
                    ExceptionDetails::setScriptId(exceptionDetails.op_arrow(), {
                        String16::fromInteger(t_1.p(), (*this).m_scriptId);
                        t_1.live()
                    });
                }
            }
            if !String16::isEmpty(&raw const (*this).m_url) {
                ExceptionDetails::setUrl(exceptionDetails.op_arrow(), &raw const (*this).m_url);
            }
            if (*this).m_stackTrace.__Cr_to_bool_const_8afed() {
                ExceptionDetails::setStackTrace(
                    exceptionDetails.op_arrow(),
                    V8StackTraceImpl::buildInspectorObjectImpl(
                        (*this).m_stackTrace.op_arrow(),
                        V8InspectorImpl::debugger(inspector),
                    ),
                );
            }
            if (*this).m_contextId != 0 {
                ExceptionDetails::setExecutionContextId(exceptionDetails.op_arrow(), (*this).m_contextId);
            }
            if includeException {
                ExceptionDetails::setException(
                    exceptionDetails.op_arrow(),
                    __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut exception),
                );
            }
            let mut data = Self::getAssociatedExceptionData(this, inspector, session);
            let _data = rt::guard(&raw mut data);
            if data.to_bool() {
                ExceptionDetails::setExceptionMetaData(
                    exceptionDetails.op_arrow(),
                    unique_ptr_DictionaryValue::new(&raw mut data),
                );
            }
            crate::gen_::src::inspector::protocol::Runtime::Frontend::exceptionThrown(
                frontend,
                (*this).m_timestamp,
                unique_ptr_ExceptionDetails::new(&raw mut exceptionDetails),
            );
            return;
        }
        if (*this).m_origin == v8_message_origin::kRevokedException {
            crate::gen_::src::inspector::protocol::Runtime::Frontend::exceptionRevoked(
                frontend,
                &raw const (*this).m_message,
                (*this).m_revokedExceptionId as i32,
            );
            return;
        }
        if (*this).m_origin == v8_message_origin::kConsole {
            let mut arguments = Self::wrapArguments(this, session, generatePreview);
            let _arguments = rt::guard(&raw mut arguments);
            let inspectorStorage = V8InspectorImpl::consoleMessageStorage(inspector, contextGroupId);
            if inspectorStorage.is_null() || V8ConsoleMessageStorage::id(inspectorStorage) != storageId {
                return;
            }
            if !arguments.to_bool() {
                unique_ptr_vector_unique_ptr_RemoteObject::op_assign_unique_ptr_vector_unique_ptr_RemoteObject_ref(
                    &raw mut arguments,
                    &mut rt::scoped(make_unique_T_712::<vector_unique_ptr_RemoteObject>(
                        vector_unique_ptr_RemoteObject::new(),
                    ))
                    .0,
                );
                if !String16::isEmpty(&raw const (*this).m_message) {
                    let mut messageArg: __Cr_unique_ptr_RemoteObject_46b3c = {
                        rt::temp!(t_3, RemoteObject_RemoteObjectBuilder<0>);
                        rt::temp!(t_2, String16);
                        *t_3.p() = RemoteObject::create();
                        RemoteObject_RemoteObjectBuilder::<2>::build(RemoteObject_RemoteObjectBuilder::<0>::setType(
                            t_3.live(),
                            {
                                String16::ctor_i8_ptr(t_2.p(), *RemoteObject_TypeEnum_String_.p());
                                t_2.live()
                            },
                        ))
                    };
                    let _messageArg = rt::guard(&raw mut messageArg);
                    RemoteObject::setValue(
                        messageArg.op_arrow(),
                        unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(
                            &mut rt::scoped(StringValue::create_String16_ref(&raw const (*this).m_message)).0,
                        ),
                    );
                    vector_unique_ptr_RemoteObject::__Cr_emplace_back_T_1091_e9251(
                        arguments.op_arrow(),
                        &raw mut messageArg,
                    );
                }
            }
            let mut consoleContext = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
            let _consoleContext = rt::guard(&raw mut consoleContext);
            if !String16::isEmpty(&raw const (*this).m_consoleContext) {
                __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut consoleContext, &raw const (*this).m_consoleContext);
            }
            let mut stackTrace = __Cr_unique_ptr_StackTrace_d8333::new_157();
            let _stackTrace = rt::guard(&raw mut stackTrace);
            if (*this).m_stackTrace.__Cr_to_bool_const_8afed() {
                match (*this).m_type {
                    console_api_type::kAssert
                    | console_api_type::kError
                    | console_api_type::kTrace
                    | console_api_type::kWarning => {
                        __Cr_unique_ptr_StackTrace_d8333::op_assign_unique_ptr_StackTrace_ref(
                            &raw mut stackTrace,
                            &mut rt::scoped(V8StackTraceImpl::buildInspectorObjectImpl(
                                (*this).m_stackTrace.op_arrow(),
                                V8InspectorImpl::debugger(inspector),
                            ))
                            .0,
                        );
                    }
                    _ => {
                        __Cr_unique_ptr_StackTrace_d8333::op_assign_unique_ptr_StackTrace_ref(
                            &raw mut stackTrace,
                            &mut rt::scoped(V8StackTraceImpl::buildInspectorObjectImpl_i32(
                                (*this).m_stackTrace.op_arrow(),
                                V8InspectorImpl::debugger(inspector),
                                0,
                            ))
                            .0,
                        );
                    }
                }
            }
            {
                rt::temp!(t_4, String16);
                rt::temp!(t_5, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
                consoleAPITypeValue(t_4.p(), (*this).m_type);
                crate::gen_::src::inspector::protocol::Runtime::Frontend::consoleAPICalled(
                    frontend,
                    t_4.live(),
                    unique_ptr_vector_unique_ptr_RemoteObject::new(&raw mut arguments),
                    (*this).m_contextId,
                    (*this).m_timestamp,
                    __Cr_unique_ptr_StackTrace_d8333::new(&raw mut stackTrace),
                    {
                        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                            t_5.p(),
                            &raw mut consoleContext,
                        );
                        t_5.live()
                    },
                );
            }
            return;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn getAssociatedExceptionData(
        this: *const Self,
        inspector: *mut V8InspectorImpl,
        session: *mut V8InspectorSessionImpl,
    ) -> unique_ptr_DictionaryValue {
        if vector_shared_ptr_Global_Value::empty(&raw const (*this).m_arguments) || (*this).m_contextId == 0 {
            return unique_ptr_DictionaryValue::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let isolate = V8InspectorImpl::isolate(inspector);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let maybe_exception = MaybeLocal::<Value>::v8_new_T_741_65e77(PersistentBase::<Value>::Get(
            (*vector_shared_ptr_Global_Value::op_index_const(&raw const (*this).m_arguments, 0)).op_arrow()
                as *const PersistentBase<Value>,
            isolate,
        ));
        let mut exception = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(&raw const maybe_exception, &raw mut exception) {
            return unique_ptr_DictionaryValue::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        V8InspectorImpl::getAssociatedExceptionDataForProtocol(inspector, exception)
    }

    pub unsafe fn wrapException(
        this: *const Self,
        session: *mut V8InspectorSessionImpl,
        generatePreview: bool,
    ) -> __Cr_unique_ptr_RemoteObject_46b3c {
        if vector_shared_ptr_Global_Value::empty(&raw const (*this).m_arguments) || (*this).m_contextId == 0 {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut inspectedContext = V8InspectorImpl::getContext_i32(
            V8InspectorSessionImpl::inspector(session),
            V8InspectorSessionImpl::contextGroupId(session),
            (*this).m_contextId,
        );
        let _inspectedContext = rt::guard(&raw mut inspectedContext);
        if !inspectedContext.__Cr_to_bool_const_8afed() {
            return __Cr_unique_ptr_RemoteObject_46b3c::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let isolate = InspectedContext::isolate(inspectedContext.op_arrow());
        let _handles = rt::scoped(HandleScope::new(isolate));
        // TODO(dgozman): should we use different object group?
        {
            rt::temp!(t_1, String16);
            V8InspectorSessionImpl::wrapObject_String16_ref(
                session,
                InspectedContext::context(inspectedContext.op_arrow()),
                PersistentBase::<Value>::Get(
                    (*vector_shared_ptr_Global_Value::op_index_const(&raw const (*this).m_arguments, 0)).op_arrow()
                        as *const PersistentBase<Value>,
                    isolate,
                ),
                {
                    String16::ctor_i8_ptr(t_1.p(), c"console".as_ptr());
                    t_1.live()
                },
                generatePreview,
            )
        }
    }

    pub unsafe fn origin(this: *const Self) -> V8MessageOrigin { (*this).m_origin }

    pub unsafe fn type_(this: *const Self) -> ConsoleAPIType { (*this).m_type }

    pub unsafe fn createForConsoleAPI(
        v8Context: Local<Context>,
        contextId: i32,
        groupId: i32,
        inspector: *mut V8InspectorImpl,
        timestamp: f64,
        type_: ConsoleAPIType,
        arguments: span_const_Local_Value,
        consoleContext: *const String16,
        mut stackTrace: unique_ptr_V8StackTraceImpl,
    ) -> unique_ptr_V8ConsoleMessage {
        let _stackTrace = rt::guard(&raw mut stackTrace);
        let isolate = Isolate::GetCurrent();
        let mut message: unique_ptr_V8ConsoleMessage = {
            rt::temp!(t_2, String16);
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            String16::ctor(t_2.p());
            Self::ctor_V8MessageOrigin(p_1, v8_message_origin::kConsole, timestamp, t_2.live());
            unique_ptr_V8ConsoleMessage::new_165(p_1)
        };
        let _message = rt::guard(&raw mut message);
        if stackTrace.to_bool()
            && !{
                let this_3 = stackTrace.op_arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::isEmpty(this_3)
            }
        {
            {
                let mut t_7 = rt::room!(StringView);
                rt::temp!(t_4, String16);
                toString16(t_4.p(), {
                    let this_5 = stackTrace.op_arrow() as *const V8StackTraceImpl;
                    t_7 = V8StackTraceImpl::topSourceURL(this_5);
                    &raw const t_7
                });
                let a_6 = t_4.live();
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*message.op_arrow()).m_url, a_6);
            }
            let this_8 = stackTrace.op_arrow() as *const V8StackTraceImpl;
            (*message.op_arrow()).m_lineNumber = V8StackTraceImpl::topLineNumber(this_8) as u32;
            let this_9 = stackTrace.op_arrow() as *const V8StackTraceImpl;
            (*message.op_arrow()).m_columnNumber = V8StackTraceImpl::topColumnNumber(this_9) as u32;
        }
        shared_ptr::<V8StackTraceImpl, *mut V8StackTraceImpl>::op_assign_V8StackTraceImpl_91af(
            &raw mut (*message.op_arrow()).m_stackTrace,
            &raw mut stackTrace,
        );
        String16::v8_inspector_op_assign_String16_ref_1bcf5(
            &raw mut (*message.op_arrow()).m_consoleContext,
            consoleContext,
        );
        (*message.op_arrow()).m_type = type_;
        (*message.op_arrow()).m_contextId = contextId;
        for arg in rt::values(arguments.begin().__i_, arguments.__Cr_end_const_2c54d().__i_) {
            let mut argument = make_shared_Global_Value_5f29(isolate, arg);
            let _argument = rt::guard(&raw mut argument);
            PersistentBase::<Value>::AnnotateStrongRetainer(
                argument.op_arrow() as *mut PersistentBase<Value>,
                kGlobalConsoleMessageHandleLabel.p() as *const i8,
            );
            vector_shared_ptr_Global_Value::__Cr_push_back_T_83bbd(
                &raw mut (*message.op_arrow()).m_arguments,
                &raw const argument,
            );
            let v_10 = EstimatedValueSize(isolate, arg);
            let p_11 = &raw mut (*message.op_arrow()).m_v8Size;
            *p_11 = (*p_11).wrapping_add(v_10);
        }
        let mut sep = false;
        for arg in rt::values(arguments.begin().__i_, arguments.__Cr_end_const_2c54d().__i_) {
            if Isolate::IsExecutionTerminating(isolate) {
                break;
            }
            if sep {
                {
                    rt::temp!(t_12, String16);
                    String16::ctor_i8_ptr(t_12.p(), c" ".as_ptr());
                    let a_13 = t_12.live() as *const String16;
                    String16::op_add_assign(&raw mut (*message.op_arrow()).m_message, a_13);
                }
            } else {
                sep = true;
            }
            {
                rt::temp!(t_14, String16);
                V8ValueStringBuilder::toString_Local_Value(t_14.p(), arg, v8Context);
                let a_15 = t_14.live() as *const String16;
                String16::op_add_assign(&raw mut (*message.op_arrow()).m_message, a_15);
            }
        }
        let mut clientLevel = Isolate::kMessageInfo;
        if type_ == console_api_type::kDebug || type_ == console_api_type::kCount || type_ == console_api_type::kTimeEnd
        {
            clientLevel = Isolate::kMessageDebug;
        } else if type_ == console_api_type::kError || type_ == console_api_type::kAssert {
            clientLevel = Isolate::kMessageError;
        } else if type_ == console_api_type::kWarning {
            clientLevel = Isolate::kMessageWarning;
        } else if type_ == console_api_type::kInfo {
            clientLevel = Isolate::kMessageInfo;
        } else if type_ == console_api_type::kLog {
            clientLevel = Isolate::kMessageLog;
        }
        if type_ != console_api_type::kClear {
            let this_16 = V8InspectorImpl::client(inspector);
            ((**(this_16 as *const *const V8InspectorClient_vtable)).consoleAPIMessage_2)(
                this_16,
                groupId,
                contextId,
                clientLevel,
                &toStringView(&raw const (*message.op_arrow()).m_message),
                &toStringView(&raw const (*message.op_arrow()).m_url),
                (*message.op_arrow()).m_lineNumber,
                (*message.op_arrow()).m_columnNumber,
                (*message.op_arrow()).m_stackTrace.get() as *mut V8StackTrace,
            );
        }
        core::mem::forget(_message);
        message
    }

    pub unsafe fn createForException(
        timestamp: f64,
        detailedMessage: *const String16,
        url: *const String16,
        lineNumber: u32,
        columnNumber: u32,
        mut stackTrace: unique_ptr_V8StackTraceImpl,
        scriptId: i32,
        isolate: *mut Isolate,
        message: *const String16,
        contextId: i32,
        exception: Local<Value>,
        exceptionId: u32,
    ) -> unique_ptr_V8ConsoleMessage {
        let _stackTrace = rt::guard(&raw mut stackTrace);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor_V8MessageOrigin(p_1, v8_message_origin::kException, timestamp, message);
        let mut consoleMessage = unique_ptr_V8ConsoleMessage::new_165(p_1);
        let _consoleMessage = rt::guard(&raw mut consoleMessage);
        Self::setLocation(
            consoleMessage.op_arrow(),
            url,
            lineNumber,
            columnNumber,
            unique_ptr_V8StackTraceImpl::new(&raw mut stackTrace),
            scriptId,
        );
        (*consoleMessage.op_arrow()).m_exceptionId = exceptionId;
        String16::v8_inspector_op_assign_String16_ref_1bcf5(
            &raw mut (*consoleMessage.op_arrow()).m_detailedMessage,
            detailedMessage,
        );
        if contextId != 0 && !exception.base.base.IsEmpty() {
            (*consoleMessage.op_arrow()).m_contextId = contextId;
            vector_shared_ptr_Global_Value::__Cr_push_back_T_8df2d(
                &raw mut (*consoleMessage.op_arrow()).m_arguments,
                &mut rt::scoped(make_shared_Global_Value_5f29(isolate, exception)).0,
            );
            let v_2 = EstimatedValueSize(isolate, exception);
            let p_3 = &raw mut (*consoleMessage.op_arrow()).m_v8Size;
            *p_3 = (*p_3).wrapping_add(v_2);
        }
        core::mem::forget(_consoleMessage);
        consoleMessage
    }

    pub unsafe fn createForRevokedException(
        timestamp: f64,
        messageText: *const String16,
        revokedExceptionId: u32,
    ) -> unique_ptr_V8ConsoleMessage {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor_V8MessageOrigin(p_1, v8_message_origin::kRevokedException, timestamp, messageText);
        let mut message = unique_ptr_V8ConsoleMessage::new_165(p_1);
        let _message = rt::guard(&raw mut message);
        (*message.op_arrow()).m_revokedExceptionId = revokedExceptionId;
        core::mem::forget(_message);
        message
    }

    pub unsafe fn contextDestroyed(this: *mut Self, contextId: i32) {
        if contextId != (*this).m_contextId {
            return;
        }
        (*this).m_contextId = 0;
        if String16::isEmpty(&raw const (*this).m_message) {
            {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), c"<message collected>".as_ptr());
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_message, t_1.live());
            }
        }
        vector_shared_ptr_Global_Value::__Cr_clear_ba729(&raw mut (*this).m_arguments);
        (*this).m_v8Size = 0;
    }
}

impl V8ConsoleMessageStorage {
    // ------------------------ V8ConsoleMessageStorage
    // ----------------------------

    pub unsafe fn ctor(this: *mut Self, inspector: *mut V8InspectorImpl, contextGroupId: i32, id: usize) {
        (*this).m_inspector = inspector;
        (*this).m_contextGroupId = contextGroupId;
        (*this).m_id = id;
        (*this).m_estimatedSize = 0;
        (*this).m_messages = __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::new();
        map_i32_PerContextData::ctor(&raw mut (*this).m_data);
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        map_i32_PerContextData::__Cr_dtor_f06fc(&raw mut (*this).m_data);
        __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::__Cr_dtor_c01c7(&raw mut (*this).m_messages);
    }
}

pub unsafe fn TraceV8ConsoleMessageEvent(origin: V8MessageOrigin, type_: ConsoleAPIType) {
    // Change in this function requires adjustment of Catapult/Telemetry metric
    // tracing/tracing/metrics/console_error_metric.html.
    // See https://crbug.com/880432
}

impl V8ConsoleMessageStorage {
    pub unsafe fn addMessage(this: *mut Self, mut message: unique_ptr_V8ConsoleMessage) {
        let _message = rt::guard(&raw mut message);
        let contextGroupId = (*this).m_contextGroupId;
        let inspector = (*this).m_inspector;
        // Capture our own id before any reentrant code can run (see
        // forEachSession() below).
        let currentId = Self::id(this);
        if V8ConsoleMessage::type_(message.op_arrow()) == console_api_type::kClear {
            Self::clear(this);
        }
        TraceV8ConsoleMessageEvent(
            V8ConsoleMessage::origin(message.op_arrow()),
            V8ConsoleMessage::type_(message.op_arrow()),
        );
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_37991(t_1.p(), V8ConsoleMessageStorage_addMessage_Lambda { message: &raw mut message });
            V8InspectorImpl::forEachSession(inspector, contextGroupId, t_1.live());
        }
        let inspectorStorage = V8InspectorImpl::consoleMessageStorage(inspector, contextGroupId);
        if inspectorStorage.is_null() || Self::id(inspectorStorage) != currentId {
            return;
        }
        // Notifying the sessions above can run arbitrary JavaScript (i.e. custom
        // formatters when generating previews for the message arguments), which
        // might destroy the context that the message belongs to. In that case
        // contextDestroyed() was already called on this storage, but since the
        // message is not yet in m_messages, its arguments were not released, and
        // would keep objects from the destroyed context alive. So we release them
        // here, just like contextDestroyed() would have done.
        let contextId = V8ConsoleMessage::contextId(message.op_arrow());
        if contextId != 0 && V8InspectorImpl::contextGroupId(inspector, contextId) != contextGroupId {
            V8ConsoleMessage::contextDestroyed(message.op_arrow(), contextId);
        }
        if __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::size(&raw const (*this).m_messages)
            == maxConsoleMessageCount as usize
        {
            (*this).m_estimatedSize = (*this).m_estimatedSize.wrapping_sub(V8ConsoleMessage::estimatedSize(
                (*__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::front::<64>(&raw mut (*this).m_messages)).op_arrow(),
            ));
            __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::__Cr_pop_front_bc8ef(&raw mut (*this).m_messages);
        }
        while (*this).m_estimatedSize.wrapping_add(V8ConsoleMessage::estimatedSize(message.op_arrow()))
            > maxConsoleMessageV8Size
            && !__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::empty(&raw const (*this).m_messages)
        {
            (*this).m_estimatedSize = (*this).m_estimatedSize.wrapping_sub(V8ConsoleMessage::estimatedSize(
                (*__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::front::<64>(&raw mut (*this).m_messages)).op_arrow(),
            ));
            __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::__Cr_pop_front_bc8ef(&raw mut (*this).m_messages);
        }
        __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::__Cr_push_back_T_92217(
            &raw mut (*this).m_messages,
            &raw mut message,
        );
        (*this).m_estimatedSize = (*this).m_estimatedSize.wrapping_add(V8ConsoleMessage::estimatedSize(
            (*__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::__Cr_back_9931f::<64>(&raw mut (*this).m_messages))
                .op_arrow(),
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStorage_addMessage_Lambda {
    pub message: *mut unique_ptr_V8ConsoleMessage,
}

impl V8ConsoleMessageStorage_addMessage_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if V8ConsoleMessage::origin((*(*this).message).op_arrow()) == v8_message_origin::kConsole {
            V8ConsoleAgentImpl::messageAdded(V8InspectorSessionImpl::consoleAgent(session), (*(*this).message).get());
        }
        V8RuntimeAgentImpl::messageAdded(V8InspectorSessionImpl::runtimeAgent(session), (*(*this).message).get());
    }
}

impl V8ConsoleMessageStorage {
    pub unsafe fn clear(this: *mut Self) {
        __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::__Cr_clear_a2927(&raw mut (*this).m_messages);
        (*this).m_estimatedSize = 0;
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::forEachSession((*this).m_inspector, (*this).m_contextGroupId, {
                __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_ctor_Lambda_void_Lambda_647_ab785(t_1.p(), V8ConsoleMessageStorage_clear_Lambda { _empty: 0 });
                t_1.live()
            });
        }
        let mut begin_1 = map_i32_PerContextData::begin::<__tree_node_1ad7>(&raw mut (*this).m_data);
        let end_1 = map_i32_PerContextData::end::<__tree_node_1ad7>(&raw mut (*this).m_data);
        while __Cr_op_ne_T_T_c0603::<i32, V8ConsoleMessageStorage_PerContextData, __tree_node_1ad7>(begin_1, end_1) {
            let data = __map_iterator::<__tree_iterator_e942>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            map_pair_i32_String16_i32::__Cr_clear_1b845(&raw mut (*data).second.m_counters);
            set_String16::__Cr_clear_45d06(&raw mut (*data).second.m_reportedDeprecationMessages);
            __map_iterator::<__tree_iterator_e942>::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStorage_clear_Lambda {
    pub _empty: u8,
}

impl V8ConsoleMessageStorage_clear_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        {
            rt::temp!(t_1, String16);
            String16::ctor_i8_ptr(t_1.p(), c"console".as_ptr());
            V8InspectorSessionImpl::releaseObjectGroup_String16_ref(session, t_1.live());
        }
    }
}

impl V8ConsoleMessageStorage {
    pub unsafe fn shouldReportDeprecationMessage(this: *mut Self, contextId: i32, method: *const String16) -> bool {
        let reportedDeprecationMessages = &raw mut (*map_i32_PerContextData::__Cr_op_index_i32_ref_c35f3(
            &raw mut (*this).m_data,
            &raw const contextId,
        ))
        .m_reportedDeprecationMessages;
        let it = set_String16::find_String16_ref(reportedDeprecationMessages, method);
        if __Cr_op_ne_T_T_76893::<String16, __Cr___tree_node_c55ed<String16, String16>>(
            it,
            set_String16::__Cr_end_f4c17::<__Cr___tree_node_c55ed<String16, String16>>(reportedDeprecationMessages),
        ) {
            return false;
        }
        set_String16::insert___tree_const_iterator_String16_d93e(reportedDeprecationMessages, it, method);
        true
    }

    pub unsafe fn count(this: *mut Self, contextId: i32, consoleContextId: i32, label: *const String16) -> i32 {
        rt::temp!(t_1, pair<i32, String16>);
        let p_2 = map_pair_i32_String16_i32::op_index_pair_i32_String16_ref(
            &raw mut (*map_i32_PerContextData::__Cr_op_index_i32_ref_c35f3(
                &raw mut (*this).m_data,
                &raw const contextId,
            ))
            .m_counters,
            {
                pair::<i32, String16>::ctor_i32_ref_String16_ref_0(t_1.p(), consoleContextId, label);
                t_1.live()
            },
        );
        *p_2 = (*p_2).wrapping_add(1);
        *p_2
    }

    pub unsafe fn countReset(this: *mut Self, contextId: i32, consoleContextId: i32, label: *const String16) -> bool {
        let counters = &raw mut (*map_i32_PerContextData::__Cr_op_index_i32_ref_c35f3(
            &raw mut (*this).m_data,
            &raw const contextId,
        ))
        .m_counters;
        let it: __map_iterator<__tree_iterator_9e58> = {
            rt::temp!(t_1, pair<i32, String16>);
            pair::<i32, String16>::ctor_i32_ref_String16_ref_0(t_1.p(), consoleContextId, label);
            map_pair_i32_String16_i32::find_pair_i32_String16_ref(counters, t_1.live())
        };
        if __Cr_op_eq_T_T_414b9::<
            pair<i32, String16>,
            i32,
            __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>,
        >(
            it,
            map_pair_i32_String16_i32::end::<
                __Cr___tree_node_c55ed<__value_type_pair_i32_String16_i32, pair_const_pair_i32_String16_i32>,
            >(counters),
        ) {
            return false;
        }
        map_pair_i32_String16_i32::__Cr_erase_T_47633(counters, it);
        true
    }

    pub unsafe fn time(this: *mut Self, contextId: i32, consoleContextId: i32, label: *const String16) -> bool {
        rt::temp!(t_1, pair<i32, String16>);
        map_pair_i32_String16_f64::try_emplace_f64(
            &raw mut (*map_i32_PerContextData::__Cr_op_index_i32_ref_c35f3(
                &raw mut (*this).m_data,
                &raw const contextId,
            ))
            .m_timers,
            {
                pair::<i32, String16>::ctor_i32_ref_String16_ref_0(t_1.p(), consoleContextId, label);
                t_1.live()
            },
            &mut {
                let this_2 = V8InspectorImpl::client((*this).m_inspector);
                ((**(this_2 as *const *const V8InspectorClient_vtable)).currentTimeMS)(this_2)
            },
        )
        .second
    }

    pub unsafe fn timeLog(
        this: *mut Self,
        contextId: i32,
        consoleContextId: i32,
        label: *const String16,
    ) -> __Cr_optional_15d95<f64> {
        let timers = &raw mut (*map_i32_PerContextData::__Cr_op_index_i32_ref_c35f3(
            &raw mut (*this).m_data,
            &raw const contextId,
        ))
        .m_timers;
        let it: __map_iterator<__tree_iterator_2192> = {
            rt::temp!(t_1, pair<i32, String16>);
            make_pair_i32_ref_String16_ref(t_1.p(), consoleContextId, label);
            map_pair_i32_String16_f64::find_pair_i32_String16_ref(timers, t_1.live())
        };
        if __Cr_op_eq_T_T_414b9::<
            pair<i32, String16>,
            f64,
            __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
        >(
            it,
            map_pair_i32_String16_f64::end::<
                __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
            >(timers),
        ) {
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        let this_2 = V8InspectorImpl::client((*this).m_inspector);
        __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(
            ((**(this_2 as *const *const V8InspectorClient_vtable)).currentTimeMS)(this_2)
                - (*__map_iterator::<__tree_iterator_2192>::__Cr_op_arrow_const_f7497(&raw const it)).second,
        )
    }

    pub unsafe fn timeEnd(
        this: *mut Self,
        contextId: i32,
        consoleContextId: i32,
        label: *const String16,
    ) -> __Cr_optional_15d95<f64> {
        let timers = &raw mut (*map_i32_PerContextData::__Cr_op_index_i32_ref_c35f3(
            &raw mut (*this).m_data,
            &raw const contextId,
        ))
        .m_timers;
        let it: __map_iterator<__tree_iterator_2192> = {
            rt::temp!(t_1, pair<i32, String16>);
            make_pair_i32_ref_String16_ref(t_1.p(), consoleContextId, label);
            map_pair_i32_String16_f64::find_pair_i32_String16_ref(timers, t_1.live())
        };
        if __Cr_op_eq_T_T_414b9::<
            pair<i32, String16>,
            f64,
            __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
        >(
            it,
            map_pair_i32_String16_f64::end::<
                __Cr___tree_node_c55ed<__value_type_pair_i32_String16_f64, pair_const_pair_i32_String16_f64>,
            >(timers),
        ) {
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        let this_2 = V8InspectorImpl::client((*this).m_inspector);
        let result: f64 = ((**(this_2 as *const *const V8InspectorClient_vtable)).currentTimeMS)(this_2)
            - (*__map_iterator::<__tree_iterator_2192>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        map_pair_i32_String16_f64::__Cr_erase_T_47633(timers, it);
        __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(result)
    }

    pub unsafe fn contextDestroyed(this: *mut Self, contextId: i32) {
        (*this).m_estimatedSize = 0;
        let mut i: usize = 0;
        while i < __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::size(&raw const (*this).m_messages) {
            V8ConsoleMessage::contextDestroyed(
                (*__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::op_index::<64>(&raw mut (*this).m_messages, i))
                    .op_arrow(),
                contextId,
            );
            (*this).m_estimatedSize = (*this).m_estimatedSize.wrapping_add(V8ConsoleMessage::estimatedSize(
                (*__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::op_index::<64>(&raw mut (*this).m_messages, i))
                    .op_arrow(),
            ));
            i = i.wrapping_add(1);
        }
        let it = map_i32_PerContextData::__Cr_find_i32_ref_11059(&raw mut (*this).m_data, &raw const contextId);
        if __Cr_op_ne_T_T_c0603::<i32, V8ConsoleMessageStorage_PerContextData, __tree_node_1ad7>(
            it,
            map_i32_PerContextData::end::<__tree_node_1ad7>(&raw mut (*this).m_data),
        ) {
            map_i32_PerContextData::__Cr_erase_i32_ref_7f801(&raw mut (*this).m_data, &raw const contextId);
        }
    }
}

pub type V8MessageOrigin = i32;
pub mod v8_message_origin {
    pub const kConsole: i32 = 0;
    pub const kException: i32 = 1;
    pub const kRevokedException: i32 = 2;
}

pub type ConsoleAPIType = i32;
pub mod console_api_type {
    pub const kLog: i32 = 0;
    pub const kDebug: i32 = 1;
    pub const kInfo: i32 = 2;
    pub const kError: i32 = 3;
    pub const kWarning: i32 = 4;
    pub const kDir: i32 = 5;
    pub const kDirXML: i32 = 6;
    pub const kTable: i32 = 7;
    pub const kTrace: i32 = 8;
    pub const kStartGroup: i32 = 9;
    pub const kStartGroupCollapsed: i32 = 10;
    pub const kEndGroup: i32 = 11;
    pub const kClear: i32 = 12;
    pub const kAssert: i32 = 13;
    pub const kTimeEnd: i32 = 14;
    pub const kCount: i32 = 15;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessage {
    pub m_origin: V8MessageOrigin,
    pub m_timestamp: f64,
    pub m_message: String16,
    pub m_url: String16,
    pub m_lineNumber: u32,
    pub m_columnNumber: u32,
    /// V8ConsoleMessage needs to be copyable to prevent a UAF. See
    /// https://crbug.com/485672657.
    pub m_stackTrace: shared_ptr<V8StackTraceImpl, *mut V8StackTraceImpl>,
    pub m_scriptId: i32,
    pub m_contextId: i32,
    pub m_type: ConsoleAPIType,
    pub m_exceptionId: u32,
    pub m_revokedExceptionId: u32,
    pub m_v8Size: i32,
    pub m_arguments: vector_shared_ptr_Global_Value,
    pub m_detailedMessage: String16,
    pub m_consoleContext: String16,
}

impl rt::Destroy for V8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ConsoleMessage) { V8ConsoleMessage::dtor(this) }
}

impl V8ConsoleMessage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).m_origin = (*p1).m_origin;
        (*this).m_timestamp = (*p1).m_timestamp;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_message, &raw const (*p1).m_message);
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_url, &raw const (*p1).m_url);
        (*this).m_lineNumber = (*p1).m_lineNumber;
        (*this).m_columnNumber = (*p1).m_columnNumber;
        (*this).m_stackTrace =
            shared_ptr::<V8StackTraceImpl, *mut V8StackTraceImpl>::__Cr_new_T_d58d3((*p1).m_stackTrace);
        (*this).m_scriptId = (*p1).m_scriptId;
        (*this).m_contextId = (*p1).m_contextId;
        (*this).m_type = (*p1).m_type;
        (*this).m_exceptionId = (*p1).m_exceptionId;
        (*this).m_revokedExceptionId = (*p1).m_revokedExceptionId;
        (*this).m_v8Size = (*p1).m_v8Size;
        vector_shared_ptr_Global_Value::__Cr_ctor_T_0fc73(&raw mut (*this).m_arguments, &raw const (*p1).m_arguments);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).m_detailedMessage,
            &raw const (*p1).m_detailedMessage,
        );
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).m_consoleContext,
            &raw const (*p1).m_consoleContext,
        );
    }

    #[inline]
    pub unsafe fn contextId(this: *const Self) -> i32 { (*this).m_contextId }

    #[inline]
    pub unsafe fn estimatedSize(this: *const Self) -> i32 {
        (*this)
            .m_v8Size
            .wrapping_add(String16::length(&raw const (*this).m_message).wrapping_mul(size_of::<u16>()) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStorage {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_contextGroupId: i32,
    pub m_id: usize,
    pub m_estimatedSize: i32,
    pub m_messages: __Cr_deque_04573<unique_ptr_V8ConsoleMessage>,
    pub m_data: map_i32_PerContextData,
}

impl V8ConsoleMessageStorage {
    /// A monotonically increasing id assigned by V8InspectorImpl when this
    /// storage instance was created.
    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).m_id }

    #[inline]
    pub unsafe fn messages(this: *const Self) -> *const __Cr_deque_04573<unique_ptr_V8ConsoleMessage> {
        &raw const (*this).m_messages
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStorage_PerContextData {
    pub m_reportedDeprecationMessages: set_String16,
    /// Corresponds to https://console.spec.whatwg.org/#count-map
    pub m_counters: map_pair_i32_String16_i32,
    /// Corresponds to https://console.spec.whatwg.org/#timer-table
    pub m_timers: map_pair_i32_String16_f64,
}

impl V8ConsoleMessageStorage_PerContextData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        set_String16::ctor(&raw mut (*this).m_reportedDeprecationMessages);
        map_pair_i32_String16_i32::ctor(&raw mut (*this).m_counters);
        map_pair_i32_String16_f64::ctor(&raw mut (*this).m_timers);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_pair_i32_String16_f64::__Cr_dtor_dbde7(&raw mut (*this).m_timers);
        map_pair_i32_String16_i32::__Cr_dtor_dbde7(&raw mut (*this).m_counters);
        set_String16::__Cr_dtor_cc4f5(&raw mut (*this).m_reportedDeprecationMessages);
    }
}
