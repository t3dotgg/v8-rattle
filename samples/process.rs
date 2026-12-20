// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From samples/process.cc

use crate::imports::{fclose, ferror, fopen, fseek, ftell, rewind, stderr};
use crate::include::libplatform::libplatform::{
    idle_task_support, in_process_stack_dumping, message_loop_behavior, priority_mode,
};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Value, ReturnValue_Value,
};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    EscapableHandleScope, HandleScope, Local_Context, Local_Data, Local_External, Local_Function,
    Local_FunctionTemplate, Local_Name, Local_Object, Local_ObjectTemplate, Local_Signature, Local_String_,
    Local_Value, MaybeLocal_Object, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value,
    v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{
    Global_Context, Global_Function, Global_ObjectTemplate, PersistentBase_Context, PersistentBase_Function,
    PersistentBase_ObjectTemplate,
};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Template, constructor_behavior,
    intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_TracingController_f7ec3;
use crate::src::copies::lib::map::{op_eq___map_iterator_5ad6_ref, op_ne___map_iterator_5ad6_ref};
use crate::src::libplatform::default_platform::{NewDefaultPlatform, PumpMessageLoop};

// *
// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequest_vtable {
    pub destroy: unsafe fn(*mut HttpRequest),
    pub delete: unsafe fn(*mut HttpRequest),
    pub Path: unsafe fn(*mut HttpRequest) -> *const string,
    pub Referrer: unsafe fn(*mut HttpRequest) -> *const string,
    pub Host: unsafe fn(*mut HttpRequest) -> *const string,
    pub UserAgent: unsafe fn(*mut HttpRequest) -> *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequest {
    pub vptr: *const rt::Table,
}

pub static HttpRequest_VTABLE: rt::Const<(rt::VTable<HttpRequest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HttpRequest_vtable {
        destroy: HttpRequest::dtor,
        delete: |p0| unsafe {
            HttpRequest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Path: |p0| rt::pure_virtual(),
        Referrer: |p0| rt::pure_virtual(),
        Host: |p0| rt::pure_virtual(),
        UserAgent: |p0| rt::pure_virtual(),
    },
},));

impl HttpRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HttpRequest_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// *
// The abstract superclass of http request processors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestProcessor_vtable {
    pub destroy: unsafe fn(*mut HttpRequestProcessor),
    pub delete: unsafe fn(*mut HttpRequestProcessor),
    pub Initialize: unsafe fn(*mut HttpRequestProcessor, *mut map_string_string, *mut map_string_string) -> bool,
    pub Process: unsafe fn(*mut HttpRequestProcessor, *mut HttpRequest) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestProcessor {
    pub vptr: *const rt::Table,
}

pub static HttpRequestProcessor_VTABLE: rt::Const<(rt::VTable<HttpRequestProcessor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HttpRequestProcessor_vtable {
            destroy: HttpRequestProcessor::dtor,
            delete: |p0| unsafe {
                HttpRequestProcessor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Initialize: |p0, p1, p2| rt::pure_virtual(),
            Process: |p0, p1| rt::pure_virtual(),
        },
    },));

impl HttpRequestProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HttpRequestProcessor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// *
// An http request processor that is scriptable using JavaScript.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsHttpRequestProcessor {
    pub base: HttpRequestProcessor,
    pub isolate_: *mut Isolate,
    pub script_: Local_String_,
    pub context_: Global_Context,
    pub process_: Global_Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsHttpRequestProcessor_vtable {
    pub destroy: unsafe fn(*mut JsHttpRequestProcessor),
    pub delete: unsafe fn(*mut JsHttpRequestProcessor),
    pub Initialize: unsafe fn(*mut JsHttpRequestProcessor, *mut map_string_string, *mut map_string_string) -> bool,
    pub Process: unsafe fn(*mut JsHttpRequestProcessor, *mut HttpRequest) -> bool,
}

impl rt::Destroy for JsHttpRequestProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsHttpRequestProcessor) { JsHttpRequestProcessor::dtor(this) }
}

pub static JsHttpRequestProcessor_VTABLE: rt::Const<(rt::VTable<JsHttpRequestProcessor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsHttpRequestProcessor_vtable {
            destroy: JsHttpRequestProcessor::dtor,
            delete: |p0| unsafe {
                JsHttpRequestProcessor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Initialize: JsHttpRequestProcessor::Initialize,
            Process: JsHttpRequestProcessor::Process,
        },
    },));

impl JsHttpRequestProcessor {
    // Creates a new processor that processes requests by invoking the
    // Process function of the JavaScript script given as an argument.
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, script: Local_String_) -> Self {
        let mut this = Self {
            base: HttpRequestProcessor::new(),
            isolate_: isolate,
            script_: script,
            context_: Global_Context::new(),
            process_: Global_Function::new(),
        };
        this.base.vptr = &raw const JsHttpRequestProcessor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetIsolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

pub unsafe fn LogCallback(info: *const FunctionCallbackInfo_Value) {
    if FunctionCallbackInfo_Value::Length(info) < 1 {
        return;
    }
    let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let arg = FunctionCallbackInfo_Value::op_index(info, 0);
    let mut value = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut value, isolate, arg);
    let _value = rt::guard(&raw mut value);
    HttpRequestProcessor::Log(String__Utf8Value::op_deref(&raw mut value));
}

impl JsHttpRequestProcessor {
    // Execute the script and fetch the Process method.
    pub unsafe fn Initialize(this: *mut Self, opts: *mut map_string_string, output: *mut map_string_string) -> bool {
        // Create a handle scope to hold the temporary references.
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        // Create a template for the global object where we set the
        // built-in global functions.
        let global = ObjectTemplate::New(Self::GetIsolate(this), Local_FunctionTemplate::new());
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&raw const global) as *mut Template,
            Self::GetIsolate(this),
            c"log".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                Self::GetIsolate(this),
                Some(LogCallback),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        // Each processor gets its own context so different processors don't
        // affect each other. Context::New returns a persistent handle which
        // is what we need for the reference to remain after we return from
        // this method. That persistent handle has to be disposed in the
        // destructor.
        let context = Context::New(
            Self::GetIsolate(this),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(global),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            Self::GetIsolate(this),
            &raw const context,
        );
        // Enter the new context so all the following operations take place
        // within it.
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // Make the options mapping available within the context
        if !Self::InstallMaps(this, opts, output) {
            return false;
        }
        // Compile and run the script
        if !Self::ExecuteScript(this, (*this).script_) {
            return false;
        }
        // The script compiled and ran correctly.  Now we fetch out the
        // Process function from the global object.
        let process_name = String_::NewFromUtf8Literal_8(
            Self::GetIsolate(this),
            c"Process".as_ptr() as *const [i8; 8],
            new_string_type::kNormal,
        );
        let mut process_val = Local_Value::new();
        // If there is no Process function, or if it is not a function,
        // bail out
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(process_name),
            ),
            &raw mut process_val,
        ) || !Value::IsFunction(Local_Value::op_arrow(&raw const process_val))
        {
            return false;
        }
        // It is a function; cast it to a Function
        let process_fun: Local_Function = process_val.As_Function();
        // Store the function in a Global handle, since we also want
        // that to remain after this call returns
        PersistentBase_Function::Reset_Function(
            &raw mut (*this).process_.base,
            Self::GetIsolate(this),
            &raw const process_fun,
        );
        // All done; all went well
        true
    }

    pub unsafe fn ExecuteScript(this: *mut Self, script: Local_String_) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        // We're just about to compile the script; set up an error handler to
        // catch any exceptions the script might throw.
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, Self::GetIsolate(this));
        let _try_catch = rt::guard(&raw mut try_catch);
        let context = Isolate::GetCurrentContext(Self::GetIsolate(this));
        // Compile the script and check for errors.
        let mut compiled_script = v8_Local_Script_c65f6::new();
        if !v8_MaybeLocal_Script_d6e5f::ToLocal_Script(
            &Script::Compile(context, script, std::ptr::null_mut::<ScriptOrigin>()),
            &raw mut compiled_script,
        ) {
            let mut error = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut error, Self::GetIsolate(this), TryCatch::Exception(&raw const try_catch));
            let _error = rt::guard(&raw mut error);
            HttpRequestProcessor::Log(String__Utf8Value::op_deref(&raw mut error));
            // The script failed to compile; bail out.
            return false;
        }
        // Run the script!
        let mut result = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const compiled_script), context),
            &raw mut result,
        ) {
            // The TryCatch above is still in effect and will have caught the error.
            let mut error = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut error, Self::GetIsolate(this), TryCatch::Exception(&raw const try_catch));
            let _error_2 = rt::guard(&raw mut error);
            HttpRequestProcessor::Log(String__Utf8Value::op_deref(&raw mut error));
            // Running the script failed; bail out.
            return false;
        }
        true
    }

    pub unsafe fn InstallMaps(this: *mut Self, opts: *mut map_string_string, output: *mut map_string_string) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        // Wrap the map object in a JavaScript wrapper
        let opts_obj = Self::WrapMap(this, opts);
        let context =
            Local_Context::New_PersistentBase_Context_ref(Self::GetIsolate(this), &raw const (*this).context_.base);
        // Set the options object as a property on the global object.
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(String_::NewFromUtf8Literal_8(
                Self::GetIsolate(this),
                c"options".as_ptr() as *const [i8; 8],
                new_string_type::kNormal,
            )),
            Local_Value::new_Object(opts_obj),
        ));
        let output_obj = Self::WrapMap(this, output);
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
            context,
            Local_Value::new_String_(String_::NewFromUtf8Literal_7(
                Self::GetIsolate(this),
                c"output".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
            Local_Value::new_Object(output_obj),
        ));
        true
    }

    pub unsafe fn Process(this: *mut Self, request: *mut HttpRequest) -> bool {
        // Create a handle scope to keep the temporary object references.
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        let context =
            Local_Context::New_PersistentBase_Context_ref(Self::GetIsolate(this), &raw const (*this).context_.base);
        // Enter this processor's context so all the remaining operations
        // take place there
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // Wrap the C++ request object in a JavaScript wrapper
        let request_obj = Self::WrapRequest(this, request);
        // Set up an exception handler before calling the Process function
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, Self::GetIsolate(this));
        let _try_catch = rt::guard(&raw mut try_catch);
        // Invoke the process function, giving the global object as 'this'
        // and one argument, the request.
        let argc: i32 = 1;
        let mut argv: [Local_Value; 1] = [Local_Value::new_Object(request_obj)];
        let process =
            Local_Function::New_PersistentBase_Function_ref(Self::GetIsolate(this), &raw const (*this).process_.base);
        let mut result = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Function::Call(
                Local_Function::op_arrow(&raw const process),
                context,
                Local_Value::new_Object(Context::Global(Local_Context::op_arrow(&raw const context))),
                argc,
                &raw mut argv as *mut Local_Value,
            ),
            &raw mut result,
        ) {
            let mut error = rt::room!(String__Utf8Value);
            String__Utf8Value::ctor(&raw mut error, Self::GetIsolate(this), TryCatch::Exception(&raw const try_catch));
            let _error = rt::guard(&raw mut error);
            HttpRequestProcessor::Log(String__Utf8Value::op_deref(&raw mut error));
            return false;
        }
        true
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JsHttpRequestProcessor_VTABLE.0.0.slots as *const rt::Table;
        // Dispose the persistent handles.  When no one else has any
        // references to the objects stored in the handles they will be
        // automatically reclaimed.
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        PersistentBase_Function::Reset(&raw mut (*this).process_.base);
        Global_Function::dtor(&raw mut (*this).process_);
        Global_Context::dtor(&raw mut (*this).context_);
        HttpRequestProcessor::dtor(this as *mut HttpRequestProcessor);
    }
}

pub static JsHttpRequestProcessor_request_template_: rt::Global<Global_ObjectTemplate> = rt::Global::zeroed();

pub unsafe fn start_JsHttpRequestProcessor_request_template_() {
    rt::at_exit(JsHttpRequestProcessor_request_template_.p());
}

pub static JsHttpRequestProcessor_map_template_: rt::Global<Global_ObjectTemplate> = rt::Global::zeroed();

pub unsafe fn start_JsHttpRequestProcessor_map_template_() { rt::at_exit(JsHttpRequestProcessor_map_template_.p()); }

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kMapTag: u16 = 6;

impl JsHttpRequestProcessor {
    // Utility function that wraps a C++ http request object in a
    // JavaScript object.
    pub unsafe fn WrapMap(this: *mut Self, obj: *mut map_string_string) -> Local_Object {
        // Local scope for temporary handles.
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, Self::GetIsolate(this));
        let _handle_scope = rt::guard(&raw mut handle_scope);
        // Fetch the template for creating JavaScript map wrappers.
        // It only has to be created once, which we do on demand.
        if (*JsHttpRequestProcessor_map_template_.p()).base.base.IsEmpty() {
            let raw_template = Self::MakeMapTemplate(Self::GetIsolate(this));
            PersistentBase_ObjectTemplate::Reset_ObjectTemplate(
                JsHttpRequestProcessor_map_template_.p() as *mut PersistentBase_ObjectTemplate,
                Self::GetIsolate(this),
                &raw const raw_template,
            );
        }
        let templ = Local_ObjectTemplate::New_PersistentBase_ObjectTemplate_ref(
            Self::GetIsolate(this),
            JsHttpRequestProcessor_map_template_.p() as *const PersistentBase_ObjectTemplate,
        );
        // Create an empty map wrapper.
        let result = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            Isolate::GetCurrentContext(Self::GetIsolate(this)),
        ));
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let map_ptr = External::New(Self::GetIsolate(this), obj as *mut rt::c_void, kMapTag);
        // Store the map pointer in the JavaScript wrapper.
        Object::SetInternalField(Local_Object::op_arrow(&raw const result), 0, Local_Data::new_External(map_ptr));
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        EscapableHandleScope::Escape_Object(&raw mut handle_scope, result)
    }

    // Utility function that extracts the C++ map pointer from a wrapper
    // object.
    pub unsafe fn UnwrapMap(obj: Local_Object) -> *mut map_string_string {
        let field: Local_External =
            Object::GetInternalField(Local_Object::op_arrow(&raw const obj), 0).As_Value().As_External();
        let ptr = External::Value(Local_External::op_arrow(&raw const field), kMapTag);
        ptr as *mut map_string_string
    }
}

// Convert a JavaScript string to a std::string.  To not bother too
// much with string encodings we just use ascii.
pub unsafe fn ObjectToString(ret: *mut string, isolate: *mut Isolate, value: Local_Value) {
    let mut utf8_value = rt::room!(String__Utf8Value);
    String__Utf8Value::ctor(&raw mut utf8_value, isolate, value);
    let _utf8_value = rt::guard(&raw mut utf8_value);
    string::ctor_0(ret, String__Utf8Value::op_deref(&raw mut utf8_value), rt::zeroed!(allocator_i8));
}

impl JsHttpRequestProcessor {
    pub unsafe fn MapGet(name: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
        if Value::IsSymbol(Local_Name::op_arrow(&raw const name) as *const Value) {
            return intercepted::kNo;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::UnwrapMap(PropertyCallbackInfo_Value::Holder(info));
        // Convert the JavaScript string to a std::string.
        let mut key = rt::room!(string);
        ObjectToString(
            &raw mut key,
            PropertyCallbackInfo_Value::GetIsolate(info),
            Local_Value::new_String_(name.As_String_()),
        );
        let _key = rt::guard(&raw mut key);
        // Look up the value if it exists using the standard STL ideom.
        let iter = map_string_string::find(obj, &raw const key);
        // If the key is not present return an empty handle as signal
        if op_eq___map_iterator_5ad6_ref(iter, map_string_string::__Cr_end_b1892(obj)) {
            return intercepted::kNo;
        }
        // Otherwise fetch the value and wrap it in a JavaScript string
        let value: *const string = &raw const (*__map_iterator_5ad6::__Cr_op_deref_const_81bc3(&raw const iter)).second;
        ReturnValue_Value::Set_String_(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo_Value::GetIsolate(info),
                string::c_str(value),
                new_string_type::kNormal,
                string::length(value) as i32,
            )),
        );
        intercepted::kYes
    }

    pub unsafe fn MapGet_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
        Self::MapGet(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MapSet(
        name: Local_Name,
        value_obj: Local_Value,
        info: *const PropertyCallbackInfo_Boolean,
    ) -> Intercepted {
        if Value::IsSymbol(Local_Name::op_arrow(&raw const name) as *const Value) {
            return intercepted::kNo;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::UnwrapMap(PropertyCallbackInfo_Boolean::Holder(info));
        // Convert the key and value to std::strings.
        let mut key = rt::room!(string);
        ObjectToString(
            &raw mut key,
            PropertyCallbackInfo_Boolean::GetIsolate(info),
            Local_Value::new_String_(name.As_String_()),
        );
        let _key = rt::guard(&raw mut key);
        let mut value = rt::room!(string);
        ObjectToString(&raw mut value, PropertyCallbackInfo_Boolean::GetIsolate(info), value_obj);
        let _value = rt::guard(&raw mut value);
        // Update the map.
        string::__Cr_op_assign_string_ref_d0e05(
            map_string_string::__Cr_op_index_string_ref_b441d(obj, &raw const key),
            &raw const value,
        );
        intercepted::kYes
    }

    pub unsafe fn MapSet_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo_Boolean) -> Intercepted {
        Self::MapSet(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeMapTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let result = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const result), 1);
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&raw const result),
            &NamedPropertyHandlerConfiguration::new(
                Some(Self::MapGet_plain),
                Some(Self::MapSet_plain),
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
        );
        // Again, return the result through the current handle scope.
        EscapableHandleScope::Escape_ObjectTemplate(&raw mut handle_scope, result)
    }
}

pub const kHttpRequestTag: u16 = 7;

impl JsHttpRequestProcessor {
    // *
    // Utility function that wraps a C++ http request object in a
    // JavaScript object.
    pub unsafe fn WrapRequest(this: *mut Self, request: *mut HttpRequest) -> Local_Object {
        // Local scope for temporary handles.
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, Self::GetIsolate(this));
        let _handle_scope = rt::guard(&raw mut handle_scope);
        // Fetch the template for creating JavaScript http request wrappers.
        // It only has to be created once, which we do on demand.
        if (*JsHttpRequestProcessor_request_template_.p()).base.base.IsEmpty() {
            let raw_template = Self::MakeRequestTemplate(Self::GetIsolate(this));
            PersistentBase_ObjectTemplate::Reset_ObjectTemplate(
                JsHttpRequestProcessor_request_template_.p() as *mut PersistentBase_ObjectTemplate,
                Self::GetIsolate(this),
                &raw const raw_template,
            );
        }
        let templ = Local_ObjectTemplate::New_PersistentBase_ObjectTemplate_ref(
            Self::GetIsolate(this),
            JsHttpRequestProcessor_request_template_.p() as *const PersistentBase_ObjectTemplate,
        );
        // Create an empty http request wrapper.
        let result = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            Isolate::GetCurrentContext(Self::GetIsolate(this)),
        ));
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let request_ptr = External::New(Self::GetIsolate(this), request as *mut rt::c_void, kHttpRequestTag);
        // Store the request pointer in the JavaScript wrapper.
        Object::SetInternalField(Local_Object::op_arrow(&raw const result), 0, Local_Data::new_External(request_ptr));
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        EscapableHandleScope::Escape_Object(&raw mut handle_scope, result)
    }

    // *
    // Utility function that extracts the C++ http request object from a
    // wrapper object.
    pub unsafe fn UnwrapRequest(obj: Local_Object) -> *mut HttpRequest {
        let field: Local_External =
            Object::GetInternalField(Local_Object::op_arrow(&raw const obj), 0).As_Value().As_External();
        let ptr = External::Value(Local_External::op_arrow(&raw const field), kHttpRequestTag);
        ptr as *mut HttpRequest
    }

    pub unsafe fn GetPath(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        // Extract the C++ request object from the JavaScript wrapper.
        let request = Self::UnwrapRequest(PropertyCallbackInfo_Value::Holder(info));
        // Fetch the path.
        let path: *const string = StringHttpRequest::Path(request as *mut StringHttpRequest);
        // Wrap the result in a JavaScript string and return it.
        ReturnValue_Value::Set_String_(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo_Value::GetIsolate(info),
                string::c_str(path),
                new_string_type::kNormal,
                string::length(path) as i32,
            )),
        );
    }

    pub unsafe fn GetPath_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::GetPath(rt::same_bytes(p0), p1)
    }

    pub unsafe fn GetReferrer(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let request = Self::UnwrapRequest(PropertyCallbackInfo_Value::Holder(info));
        let path: *const string = StringHttpRequest::Referrer(request as *mut StringHttpRequest);
        ReturnValue_Value::Set_String_(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo_Value::GetIsolate(info),
                string::c_str(path),
                new_string_type::kNormal,
                string::length(path) as i32,
            )),
        );
    }

    pub unsafe fn GetReferrer_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::GetReferrer(rt::same_bytes(p0), p1)
    }

    pub unsafe fn GetHost(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let request = Self::UnwrapRequest(PropertyCallbackInfo_Value::Holder(info));
        let path: *const string = StringHttpRequest::Host(request as *mut StringHttpRequest);
        ReturnValue_Value::Set_String_(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo_Value::GetIsolate(info),
                string::c_str(path),
                new_string_type::kNormal,
                string::length(path) as i32,
            )),
        );
    }

    pub unsafe fn GetHost_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::GetHost(rt::same_bytes(p0), p1)
    }

    pub unsafe fn GetUserAgent(name: Local_Name, info: *const PropertyCallbackInfo_Value) {
        let request = Self::UnwrapRequest(PropertyCallbackInfo_Value::Holder(info));
        let path: *const string = StringHttpRequest::UserAgent(request as *mut StringHttpRequest);
        ReturnValue_Value::Set_String_(
            &mut PropertyCallbackInfo_Value::GetReturnValue(info),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo_Value::GetIsolate(info),
                string::c_str(path),
                new_string_type::kNormal,
                string::length(path) as i32,
            )),
        );
    }

    pub unsafe fn GetUserAgent_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) {
        Self::GetUserAgent(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MakeRequestTemplate(isolate: *mut Isolate) -> Local_ObjectTemplate {
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(&raw mut handle_scope, isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let result = ObjectTemplate::New(isolate, Local_FunctionTemplate::new());
        ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const result), 1);
        // Add accessors for each of the fields of the request.
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const result) as *mut Template,
            Local_Name::new_String_(String_::NewFromUtf8Literal_5(
                isolate,
                c"path".as_ptr() as *const [i8; 5],
                new_string_type::kInternalized,
            )),
            Some(Self::GetPath_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const result) as *mut Template,
            Local_Name::new_String_(String_::NewFromUtf8Literal_9(
                isolate,
                c"referrer".as_ptr() as *const [i8; 9],
                new_string_type::kInternalized,
            )),
            Some(Self::GetReferrer_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const result) as *mut Template,
            Local_Name::new_String_(String_::NewFromUtf8Literal_5(
                isolate,
                c"host".as_ptr() as *const [i8; 5],
                new_string_type::kInternalized,
            )),
            Some(Self::GetHost_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local_ObjectTemplate::op_arrow(&raw const result) as *mut Template,
            Local_Name::new_String_(String_::NewFromUtf8Literal_10(
                isolate,
                c"userAgent".as_ptr() as *const [i8; 10],
                new_string_type::kInternalized,
            )),
            Some(Self::GetUserAgent_plain),
            None,
            Local_Data::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        // Again, return the result through the current handle scope.
        EscapableHandleScope::Escape_ObjectTemplate(&raw mut handle_scope, result)
    }
}

impl HttpRequestProcessor {
    pub unsafe fn Log(event: *const i8) { rt::printf(c"Logged: %s\n".as_ptr(), rt::va!(event)); }
}

// *
// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequest {
    pub base: HttpRequest,
    pub path_: string,
    pub referrer_: string,
    pub host_: string,
    pub user_agent_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequest_vtable {
    pub destroy: unsafe fn(*mut StringHttpRequest),
    pub delete: unsafe fn(*mut StringHttpRequest),
    pub Path: unsafe fn(*mut StringHttpRequest) -> *const string,
    pub Referrer: unsafe fn(*mut StringHttpRequest) -> *const string,
    pub Host: unsafe fn(*mut StringHttpRequest) -> *const string,
    pub UserAgent: unsafe fn(*mut StringHttpRequest) -> *const string,
}

impl rt::Destroy for StringHttpRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringHttpRequest) { StringHttpRequest::dtor(this) }
}

pub static StringHttpRequest_VTABLE: rt::Const<(rt::VTable<StringHttpRequest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringHttpRequest_vtable {
            destroy: StringHttpRequest::dtor,
            delete: |p0| unsafe {
                StringHttpRequest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Path: StringHttpRequest::Path,
            Referrer: StringHttpRequest::Referrer,
            Host: StringHttpRequest::Host,
            UserAgent: StringHttpRequest::UserAgent,
        },
    },));

impl StringHttpRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringHttpRequest_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).user_agent_);
        string::dtor(&raw mut (*this).host_);
        string::dtor(&raw mut (*this).referrer_);
        string::dtor(&raw mut (*this).path_);
        HttpRequest::dtor(this as *mut HttpRequest);
    }

    #[inline]
    pub unsafe fn Path(this: *mut Self) -> *const string { &raw const (*this).path_ }

    #[inline]
    pub unsafe fn Referrer(this: *mut Self) -> *const string { &raw const (*this).referrer_ }

    #[inline]
    pub unsafe fn Host(this: *mut Self) -> *const string { &raw const (*this).host_ }

    #[inline]
    pub unsafe fn UserAgent(this: *mut Self) -> *const string { &raw const (*this).user_agent_ }

    pub unsafe fn ctor(
        this: *mut Self,
        path: *const string,
        referrer: *const string,
        host: *const string,
        user_agent: *const string,
    ) {
        *(this as *mut HttpRequest) = HttpRequest::new();
        (*this).base.vptr = &raw const StringHttpRequest_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).path_, path);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).referrer_, referrer);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).host_, host);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).user_agent_, user_agent);
    }
}

pub unsafe fn ParseOptions(argc: i32, argv: *mut *mut i8, options: *mut map_string_string, file: *mut string) {
    for i in 1..argc {
        let mut arg = rt::room!(string);
        string::ctor_0(&raw mut arg, *argv.offset(i as isize), rt::zeroed!(allocator_i8));
        let _arg = rt::guard(&raw mut arg);
        let index = string::find(&raw const arg, b'=' as i8, 0);
        if index == usize::MAX {
            string::__Cr_op_assign_string_ref_d0e05(file, &raw const arg);
        } else {
            let mut key = rt::room!(string);
            string::substr(&raw mut key, &raw const arg, 0, index);
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            string::substr(&raw mut value, &raw const arg, index.wrapping_add(1), usize::MAX);
            let _value = rt::guard(&raw mut value);
            string::__Cr_op_assign_string_ref_d0e05(
                map_string_string::__Cr_op_index_string_ref_b441d(options, &raw const key),
                &raw const value,
            );
        }
    }
}

// Reads a file into a v8 string.
pub unsafe fn ReadFile(isolate: *mut Isolate, name: *const string) -> MaybeLocal_String_ {
    let file = fopen(string::c_str(name), c"rb".as_ptr());
    if file.is_null() {
        return MaybeLocal_String_::new();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    let n_1 = size.wrapping_add(1);
    let mut chars = unique_ptr_i8_array::new_i8_ptr_496f(rt::operator_new(rt::array_size::<i8>(n_1, 0)) as *mut i8);
    let _chars = rt::guard(&raw mut chars);
    *chars.get().add(size) = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.get().add(i) as *mut rt::c_void, 1, size.wrapping_sub(i), file));
        if ferror(file) != 0 {
            fclose(file);
            return MaybeLocal_String_::new();
        }
    }
    fclose(file);
    let result = String_::NewFromUtf8(isolate, chars.get(), new_string_type::kNormal, size as i32);
    result
}

pub const kSampleSize: i32 = 6;

pub static kSampleRequests: rt::Global<[StringHttpRequest; 6]> = rt::Global::zeroed();

pub unsafe fn start_kSampleRequests() {
    {
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_8, string);
        rt::temp!(t_9, string);
        rt::temp!(t_10, string);
        rt::temp!(t_11, string);
        rt::temp!(t_12, string);
        rt::temp!(t_13, string);
        rt::temp!(t_14, string);
        rt::temp!(t_15, string);
        rt::temp!(t_16, string);
        rt::temp!(t_17, string);
        rt::temp!(t_18, string);
        rt::temp!(t_19, string);
        rt::temp!(t_20, string);
        rt::temp!(t_21, string);
        rt::temp!(t_22, string);
        rt::temp!(t_23, string);
        rt::temp!(t_24, string);
        rt::temp!(t_25, string);
        let a_1 = kSampleRequests.p() as *mut StringHttpRequest;
        string::ctor_0(t_2.p(), c"/process.cc".as_ptr(), rt::zeroed!(allocator_i8));
        StringHttpRequest::ctor(
            a_1,
            t_2.live(),
            {
                string::ctor_0(t_3.p(), c"localhost".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            },
            {
                string::ctor_0(t_4.p(), c"google.com".as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
            {
                string::ctor_0(t_5.p(), c"firefox".as_ptr(), rt::zeroed!(allocator_i8));
                t_5.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(1),
            {
                string::ctor_0(t_6.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            },
            {
                string::ctor_0(t_7.p(), c"localhost".as_ptr(), rt::zeroed!(allocator_i8));
                t_7.live()
            },
            {
                string::ctor_0(t_8.p(), c"google.net".as_ptr(), rt::zeroed!(allocator_i8));
                t_8.live()
            },
            {
                string::ctor_0(t_9.p(), c"firefox".as_ptr(), rt::zeroed!(allocator_i8));
                t_9.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(2),
            {
                string::ctor_0(t_10.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                t_10.live()
            },
            {
                string::ctor_0(t_11.p(), c"localhost".as_ptr(), rt::zeroed!(allocator_i8));
                t_11.live()
            },
            {
                string::ctor_0(t_12.p(), c"google.org".as_ptr(), rt::zeroed!(allocator_i8));
                t_12.live()
            },
            {
                string::ctor_0(t_13.p(), c"safari".as_ptr(), rt::zeroed!(allocator_i8));
                t_13.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(3),
            {
                string::ctor_0(t_14.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                t_14.live()
            },
            {
                string::ctor_0(t_15.p(), c"localhost".as_ptr(), rt::zeroed!(allocator_i8));
                t_15.live()
            },
            {
                string::ctor_0(t_16.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator_i8));
                t_16.live()
            },
            {
                string::ctor_0(t_17.p(), c"ie".as_ptr(), rt::zeroed!(allocator_i8));
                t_17.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(4),
            {
                string::ctor_0(t_18.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                t_18.live()
            },
            {
                string::ctor_0(t_19.p(), c"localhost".as_ptr(), rt::zeroed!(allocator_i8));
                t_19.live()
            },
            {
                string::ctor_0(t_20.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator_i8));
                t_20.live()
            },
            {
                string::ctor_0(t_21.p(), c"safari".as_ptr(), rt::zeroed!(allocator_i8));
                t_21.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(5),
            {
                string::ctor_0(t_22.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                t_22.live()
            },
            {
                string::ctor_0(t_23.p(), c"localhost".as_ptr(), rt::zeroed!(allocator_i8));
                t_23.live()
            },
            {
                string::ctor_0(t_24.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator_i8));
                t_24.live()
            },
            {
                string::ctor_0(t_25.p(), c"firefox".as_ptr(), rt::zeroed!(allocator_i8));
                t_25.live()
            },
        );
    }
    rt::at_exit(kSampleRequests.p());
}

pub unsafe fn ProcessEntries(
    isolate: *mut Isolate,
    platform: *mut Platform,
    processor: *mut HttpRequestProcessor,
    count: i32,
    reqs: *mut StringHttpRequest,
) -> bool {
    for i in 0..count {
        let result: bool = JsHttpRequestProcessor::Process(
            processor as *mut JsHttpRequestProcessor,
            reqs.offset(i as isize) as *mut HttpRequest,
        );
        while PumpMessageLoop(platform, isolate, message_loop_behavior::kDoNotWait) {}
        if !result {
            return false;
        }
    }
    true
}

pub unsafe fn PrintMap(m: *mut map_string_string) {
    let mut i = map_string_string::__Cr_begin_8cb0b(m);
    while op_ne___map_iterator_5ad6_ref(i, map_string_string::__Cr_end_b1892(m)) {
        {
            let mut entry = rt::room!(pair_string_string);
            pair_string_string::ctor_const_string_string_0(
                &raw mut entry,
                __map_iterator_5ad6::__Cr_op_deref_const_81bc3(&raw const i),
            );
            let _entry = rt::guard(&raw mut entry);
            rt::printf(
                c"%s: %s\n".as_ptr(),
                rt::va!(string::c_str(&raw const entry.first), string::c_str(&raw const entry.second)),
            );
        }
        __map_iterator_5ad6::op_post_inc(&raw mut i, 0);
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    if !V8::InitializeICUDefaultLocation(*argv.add(0), std::ptr::null::<i8>()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".as_ptr(), rt::va!());
        return 1;
    }
    V8::InitializeExternalStartupData(*argv.add(0));
    let mut platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::Initialize();
    let mut options = rt::room!(map_string_string);
    map_string_string::__Cr_ctor_fa1d5(&raw mut options);
    let _options = rt::guard(&raw mut options);
    let mut file = rt::room!(string);
    string::ctor(&raw mut file);
    let _file = rt::guard(&raw mut file);
    ParseOptions(argc, argv, &raw mut options, &raw mut file);
    if string::empty(&raw const file) {
        rt::fprintf(*stderr.p(), c"No script was specified.\n".as_ptr(), rt::va!());
        return 1;
    }
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
    let isolate = Isolate::New(create_params);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut source = Local_String_::new();
    if !MaybeLocal_String_::ToLocal_String_(&ReadFile(isolate, &raw const file), &raw mut source) {
        rt::fprintf(*stderr.p(), c"Error reading '%s'.\n".as_ptr(), rt::va!(string::c_str(&raw const file)));
        return 1;
    }
    let mut processor = JsHttpRequestProcessor::new(isolate, source);
    let _processor = rt::guard(&raw mut processor);
    let mut output = rt::room!(map_string_string);
    map_string_string::__Cr_ctor_fa1d5(&raw mut output);
    let _output = rt::guard(&raw mut output);
    if !JsHttpRequestProcessor::Initialize(&raw mut processor, &raw mut options, &raw mut output) {
        rt::fprintf(*stderr.p(), c"Error initializing processor.\n".as_ptr(), rt::va!());
        return 1;
    }
    if !ProcessEntries(
        isolate,
        platform.get(),
        &raw mut processor as *mut HttpRequestProcessor,
        kSampleSize,
        kSampleRequests.p() as *mut StringHttpRequest,
    ) {
        return 1;
    }
    PrintMap(&raw mut output);
    0
}
