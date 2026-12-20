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
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Boolean, Name, String_, String__Utf8Value, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, Template,
    constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_TracingController_f7ec3, unique_ptr_i8_array};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_af2b};
use crate::lib::__utility::pair::pair_const_string_const_string;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_string_string};
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::opaque::__value_type_const_string_const_string;
use crate::src::libplatform::default_platform::{NewDefaultPlatform, PumpMessageLoop};

// These interfaces represent an existing request processing interface.
// The idea is to imagine a real application that uses these interfaces
// and then add scripting capabilities that allow you to interact with
// the objects through JavaScript.

/// *
/// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequest_vtable {
    pub destroy: unsafe fn(*mut HttpRequest),
    pub delete: unsafe fn(*mut HttpRequest),
    pub Path: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
    pub Referrer: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
    pub Host: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
    pub UserAgent: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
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

/// *
/// The abstract superclass of http request processors.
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

/// *
/// An http request processor that is scriptable using JavaScript.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsHttpRequestProcessor {
    pub base: HttpRequestProcessor,
    pub isolate_: *mut Isolate,
    pub script_: Local<String_>,
    pub context_: Global<Context>,
    pub process_: Global<Function>,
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
    /// Creates a new processor that processes requests by invoking the
    /// Process function of the JavaScript script given as an argument.
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, script: Local<String_>) -> Self {
        let mut this = Self {
            base: HttpRequestProcessor::new(),
            isolate_: isolate,
            script_: script,
            context_: Global::<Context>::new(),
            process_: Global::<Function>::new(),
        };
        this.base.vptr = &raw const JsHttpRequestProcessor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetIsolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

// -------------------------
// --- P r o c e s s o r ---
// -------------------------

pub unsafe fn LogCallback(info: *const FunctionCallbackInfo<Value>) {
    if FunctionCallbackInfo::<Value>::Length(info) < 1 {
        return;
    }
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let arg = FunctionCallbackInfo::<Value>::op_index::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info, 0);
    rt::local!(value, String__Utf8Value);
    String__Utf8Value::ctor(value, isolate, arg);
    let _value = rt::guard(value);
    HttpRequestProcessor::Log(String__Utf8Value::op_deref(value));
}

impl JsHttpRequestProcessor {
    /// Execute the script and fetch the Process method.
    pub unsafe fn Initialize(this: *mut Self, opts: *mut map_string_string, output: *mut map_string_string) -> bool {
        // Create a handle scope to hold the temporary references.
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        // Create a template for the global object where we set the
        // built-in global functions.
        let global = ObjectTemplate::New(Self::GetIsolate(this), Local::<FunctionTemplate>::new());
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Self::GetIsolate(this),
            c"log".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                Self::GetIsolate(this),
                Some(LogCallback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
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
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            Self::GetIsolate(this),
            &raw const context,
        );
        // Enter the new context so all the following operations take place
        // within it.
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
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
        let process_name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
            Self::GetIsolate(this),
            c"Process".as_ptr() as *const [i8; 8],
            new_string_type::kNormal,
        );
        let mut process_val = Local::<Value>::new();
        // If there is no Process function, or if it is not a function,
        // bail out
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Value>::new_T_373::<String_>(process_name),
            ),
            &raw mut process_val,
        ) || !Value::IsFunction(Local::<Value>::op_arrow(&raw const process_val))
        {
            return false;
        }
        // It is a function; cast it to a Function
        let process_fun = process_val.v8_As_const_432_fa655::<Function>();
        // Store the function in a Global handle, since we also want
        // that to remain after this call returns
        PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).process_.base,
            Self::GetIsolate(this),
            &raw const process_fun,
        );
        // All done; all went well
        true
    }

    /// Execute the script associated with this processor and extract the
    /// Process function.  Returns true if this succeeded, otherwise false.
    pub unsafe fn ExecuteScript(this: *mut Self, script: Local<String_>) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        // We're just about to compile the script; set up an error handler to
        // catch any exceptions the script might throw.
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, Self::GetIsolate(this));
        let _try_catch = rt::guard(try_catch);
        let context = Isolate::GetCurrentContext(Self::GetIsolate(this));
        // Compile the script and check for errors.
        let mut compiled_script = Local::<Script>::new();
        if !MaybeLocal::<Script>::v8_ToLocal_T_const_756_2b9e9(
            &Script::Compile(context, script, std::ptr::null_mut::<ScriptOrigin>()),
            &raw mut compiled_script,
        ) {
            rt::local!(error, String__Utf8Value);
            String__Utf8Value::ctor(error, Self::GetIsolate(this), TryCatch::Exception(try_catch));
            let _error = rt::guard(error);
            HttpRequestProcessor::Log(String__Utf8Value::op_deref(error));
            // The script failed to compile; bail out.
            return false;
        }
        // Run the script!
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Script::Run(Local::<Script>::op_arrow(&raw const compiled_script), context),
            &raw mut result,
        ) {
            // The TryCatch above is still in effect and will have caught the error.
            rt::local!(error, String__Utf8Value);
            String__Utf8Value::ctor(error, Self::GetIsolate(this), TryCatch::Exception(try_catch));
            let _error_2 = rt::guard(error);
            HttpRequestProcessor::Log(String__Utf8Value::op_deref(error));
            // Running the script failed; bail out.
            return false;
        }
        true
    }

    /// Wrap the options and output map in a JavaScript objects and
    /// install it in the global namespace as 'options' and 'output'.
    pub unsafe fn InstallMaps(this: *mut Self, opts: *mut map_string_string, output: *mut map_string_string) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        // Wrap the map object in a JavaScript wrapper
        let opts_obj = Self::WrapMap(this, opts);
        let context =
            Local::<Context>::v8_New_Isolate_ptr_T_4951b(Self::GetIsolate(this), &raw const (*this).context_.base);
        // Set the options object as a property on the global object.
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                Self::GetIsolate(this),
                c"options".as_ptr() as *const [i8; 8],
                new_string_type::kNormal,
            )),
            Local::<Value>::new_T_373::<Object>(opts_obj),
        ));
        let output_obj = Self::WrapMap(this, output);
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<7, 7>(
                Self::GetIsolate(this),
                c"output".as_ptr() as *const [i8; 7],
                new_string_type::kNormal,
            )),
            Local::<Value>::new_T_373::<Object>(output_obj),
        ));
        true
    }

    pub unsafe fn Process(this: *mut Self, request: *mut HttpRequest) -> bool {
        // Create a handle scope to keep the temporary object references.
        let _handle_scope = rt::scoped(HandleScope::new(Self::GetIsolate(this)));
        let context =
            Local::<Context>::v8_New_Isolate_ptr_T_4951b(Self::GetIsolate(this), &raw const (*this).context_.base);
        // Enter this processor's context so all the remaining operations
        // take place there
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Wrap the C++ request object in a JavaScript wrapper
        let request_obj = Self::WrapRequest(this, request);
        // Set up an exception handler before calling the Process function
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, Self::GetIsolate(this));
        let _try_catch = rt::guard(try_catch);
        // Invoke the process function, giving the global object as 'this'
        // and one argument, the request.
        let argc: i32 = 1;
        let mut argv: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Object>(request_obj)];
        let process =
            Local::<Function>::v8_New_Isolate_ptr_T_4951b(Self::GetIsolate(this), &raw const (*this).process_.base);
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Function::Call(
                Local::<Function>::op_arrow(&raw const process),
                context,
                Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const context))),
                argc,
                &raw mut argv as *mut Local<Value>,
            ),
            &raw mut result,
        ) {
            rt::local!(error, String__Utf8Value);
            String__Utf8Value::ctor(error, Self::GetIsolate(this), TryCatch::Exception(try_catch));
            let _error = rt::guard(error);
            HttpRequestProcessor::Log(String__Utf8Value::op_deref(error));
            return false;
        }
        true
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JsHttpRequestProcessor_VTABLE.0.0.slots as *const rt::Table;
        // Dispose the persistent handles.  When no one else has any
        // references to the objects stored in the handles they will be
        // automatically reclaimed.
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        PersistentBase::<Function>::Reset(&raw mut (*this).process_.base);
        Global::<Function>::dtor(&raw mut (*this).process_);
        Global::<Context>::dtor(&raw mut (*this).context_);
        HttpRequestProcessor::dtor(this as *mut HttpRequestProcessor);
    }
}

pub static JsHttpRequestProcessor_request_template_: rt::Global<Global<ObjectTemplate>> = rt::Global::zeroed();

pub unsafe fn start_JsHttpRequestProcessor_request_template_() {
    rt::at_exit!(JsHttpRequestProcessor_request_template_.p());
}

pub static JsHttpRequestProcessor_map_template_: rt::Global<Global<ObjectTemplate>> = rt::Global::zeroed();

pub unsafe fn start_JsHttpRequestProcessor_map_template_() {
    rt::at_exit!(JsHttpRequestProcessor_map_template_.p());
}

// -----------------------------------
// --- A c c e s s i n g   M a p s ---
// -----------------------------------

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kMapTag: u16 = 6;

impl JsHttpRequestProcessor {
    /// Utility methods for wrapping C++ objects as JavaScript objects,
    /// and going back again.
    /// Utility function that wraps a C++ http request object in a
    /// JavaScript object.
    pub unsafe fn WrapMap(this: *mut Self, obj: *mut map_string_string) -> Local<Object> {
        // Local scope for temporary handles.
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, Self::GetIsolate(this));
        let _handle_scope = rt::guard(handle_scope);
        // Fetch the template for creating JavaScript map wrappers.
        // It only has to be created once, which we do on demand.
        if (*JsHttpRequestProcessor_map_template_.p()).base.base.IsEmpty() {
            let raw_template = Self::MakeMapTemplate(Self::GetIsolate(this));
            PersistentBase::<ObjectTemplate>::v8_Reset_Isolate_ptr_T_465_379b9(
                JsHttpRequestProcessor_map_template_.p() as *mut PersistentBase<ObjectTemplate>,
                Self::GetIsolate(this),
                &raw const raw_template,
            );
        }
        let templ = Local::<ObjectTemplate>::v8_New_Isolate_ptr_T_4951b(
            Self::GetIsolate(this),
            JsHttpRequestProcessor_map_template_.p() as *const PersistentBase<ObjectTemplate>,
        );
        // Create an empty map wrapper.
        let result = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            Isolate::GetCurrentContext(Self::GetIsolate(this)),
        ));
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let map_ptr = External::New(Self::GetIsolate(this), obj as *mut rt::c_void, kMapTag);
        // Store the map pointer in the JavaScript wrapper.
        Object::SetInternalField(
            Local::<Object>::op_arrow(&raw const result),
            0,
            Local::<Data>::new_T_373::<External>(map_ptr),
        );
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        EscapableHandleScope::Escape::<Object>(handle_scope, result)
    }

    /// Utility function that extracts the C++ map pointer from a wrapper
    /// object.
    pub unsafe fn UnwrapMap(obj: Local<Object>) -> *mut map_string_string {
        let field = Object::GetInternalField(Local::<Object>::op_arrow(&raw const obj), 0)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<External>();
        let ptr = External::Value(Local::<External>::op_arrow(&raw const field), kMapTag);
        ptr as *mut map_string_string
    }
}

/// Convert a JavaScript string to a std::string.  To not bother too
/// much with string encodings we just use ascii.
pub unsafe fn ObjectToString(ret: *mut basic_string<i8>, isolate: *mut Isolate, value: Local<Value>) {
    rt::local!(utf8_value, String__Utf8Value);
    String__Utf8Value::ctor(utf8_value, isolate, value);
    let _utf8_value = rt::guard(utf8_value);
    <basic_string<i8>>::ctor_0(ret, String__Utf8Value::op_deref(utf8_value), rt::zeroed!(allocator<i8>));
}

impl JsHttpRequestProcessor {
    /// Callbacks that access maps
    pub unsafe fn MapGet(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        if Value::IsSymbol(Local::<Name>::op_arrow(&raw const name) as *const Value) {
            return intercepted::kNo;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::UnwrapMap(PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info));
        // Convert the JavaScript string to a std::string.
        rt::local!(key, basic_string<i8>);
        ObjectToString(
            key,
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            Local::<Value>::new_T_373::<String_>(name.v8_As_const_432_fa655::<String_>()),
        );
        let _key = rt::guard(key);
        // Look up the value if it exists using the standard STL ideom.
        let iter = map_string_string::__Cr_find_string_ref_ad113(obj, key);
        // If the key is not present return an empty handle as signal
        if __Cr_op_eq_T_T_414b9::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            iter,
            map_string_string::end::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(obj),
        ) {
            return intercepted::kNo;
        }
        // Otherwise fetch the value and wrap it in a JavaScript string
        let value =
            &raw const (*__map_iterator::<__tree_iterator_af2b>::__Cr_op_deref_const_c8ca7(&raw const iter)).second;
        ReturnValue::<Value>::Set_T::<String_>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                <basic_string<i8>>::__Cr_c_str_const_e0295(value),
                new_string_type::kNormal,
                <basic_string<i8>>::__Cr_length_const_f9999(value) as i32,
            )),
        );
        intercepted::kYes
    }

    pub unsafe fn MapGet_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
        Self::MapGet(rt::same_bytes(p0), p1)
    }

    pub unsafe fn MapSet(
        name: Local<Name>,
        value_obj: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        if Value::IsSymbol(Local::<Name>::op_arrow(&raw const name) as *const Value) {
            return intercepted::kNo;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::UnwrapMap(PropertyCallbackInfo::<Boolean>::Holder::<
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kHolderIndex },
        >(info));
        // Convert the key and value to std::strings.
        rt::local!(key, basic_string<i8>);
        ObjectToString(
            key,
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            Local::<Value>::new_T_373::<String_>(name.v8_As_const_432_fa655::<String_>()),
        );
        let _key = rt::guard(key);
        rt::local!(value, basic_string<i8>);
        ObjectToString(
            value,
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
            value_obj,
        );
        let _value = rt::guard(value);
        // Update the map.
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            map_string_string::__Cr_op_index_string_ref_b441d(obj, key),
            value,
        );
        intercepted::kYes
    }

    pub unsafe fn MapSet_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
        Self::MapSet(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    pub unsafe fn MakeMapTemplate(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, isolate);
        let _handle_scope = rt::guard(handle_scope);
        let result = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::SetInternalFieldCount(Local::<ObjectTemplate>::op_arrow(&raw const result), 1);
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const result),
            &NamedPropertyHandlerConfiguration::new(
                Some(Self::MapGet_plain),
                Some(Self::MapSet_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
        );
        // Again, return the result through the current handle scope.
        EscapableHandleScope::Escape::<ObjectTemplate>(handle_scope, result)
    }
}

// -------------------------------------------
// --- A c c e s s i n g   R e q u e s t s ---
// -------------------------------------------

pub const kHttpRequestTag: u16 = 7;

impl JsHttpRequestProcessor {
    /// *
    /// Utility function that wraps a C++ http request object in a
    /// JavaScript object.
    pub unsafe fn WrapRequest(this: *mut Self, request: *mut HttpRequest) -> Local<Object> {
        // Local scope for temporary handles.
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, Self::GetIsolate(this));
        let _handle_scope = rt::guard(handle_scope);
        // Fetch the template for creating JavaScript http request wrappers.
        // It only has to be created once, which we do on demand.
        if (*JsHttpRequestProcessor_request_template_.p()).base.base.IsEmpty() {
            let raw_template = Self::MakeRequestTemplate(Self::GetIsolate(this));
            PersistentBase::<ObjectTemplate>::v8_Reset_Isolate_ptr_T_465_379b9(
                JsHttpRequestProcessor_request_template_.p() as *mut PersistentBase<ObjectTemplate>,
                Self::GetIsolate(this),
                &raw const raw_template,
            );
        }
        let templ = Local::<ObjectTemplate>::v8_New_Isolate_ptr_T_4951b(
            Self::GetIsolate(this),
            JsHttpRequestProcessor_request_template_.p() as *const PersistentBase<ObjectTemplate>,
        );
        // Create an empty http request wrapper.
        let result = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            Isolate::GetCurrentContext(Self::GetIsolate(this)),
        ));
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let request_ptr = External::New(Self::GetIsolate(this), request as *mut rt::c_void, kHttpRequestTag);
        // Store the request pointer in the JavaScript wrapper.
        Object::SetInternalField(
            Local::<Object>::op_arrow(&raw const result),
            0,
            Local::<Data>::new_T_373::<External>(request_ptr),
        );
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        EscapableHandleScope::Escape::<Object>(handle_scope, result)
    }

    /// *
    /// Utility function that extracts the C++ http request object from a
    /// wrapper object.
    pub unsafe fn UnwrapRequest(obj: Local<Object>) -> *mut HttpRequest {
        let field = Object::GetInternalField(Local::<Object>::op_arrow(&raw const obj), 0)
            .v8_As_const_432_fa655::<Value>()
            .v8_As_const_432_fa655::<External>();
        let ptr = External::Value(Local::<External>::op_arrow(&raw const field), kHttpRequestTag);
        ptr as *mut HttpRequest
    }

    /// Callbacks that access the individual fields of request objects.
    pub unsafe fn GetPath(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        // Extract the C++ request object from the JavaScript wrapper.
        let request = Self::UnwrapRequest(PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info));
        // Fetch the path.
        let path: *const basic_string<i8> = StringHttpRequest::Path(request as *mut StringHttpRequest);
        // Wrap the result in a JavaScript string and return it.
        ReturnValue::<Value>::Set_T::<String_>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                new_string_type::kNormal,
                <basic_string<i8>>::__Cr_length_const_f9999(path) as i32,
            )),
        );
    }

    pub unsafe fn GetPath_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::GetPath(rt::same_bytes(p0), p1)
    }

    pub unsafe fn GetReferrer(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let request = Self::UnwrapRequest(PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info));
        let path: *const basic_string<i8> = StringHttpRequest::Referrer(request as *mut StringHttpRequest);
        ReturnValue::<Value>::Set_T::<String_>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                new_string_type::kNormal,
                <basic_string<i8>>::__Cr_length_const_f9999(path) as i32,
            )),
        );
    }

    pub unsafe fn GetReferrer_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::GetReferrer(rt::same_bytes(p0), p1)
    }

    pub unsafe fn GetHost(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let request = Self::UnwrapRequest(PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info));
        let path: *const basic_string<i8> = StringHttpRequest::Host(request as *mut StringHttpRequest);
        ReturnValue::<Value>::Set_T::<String_>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                new_string_type::kNormal,
                <basic_string<i8>>::__Cr_length_const_f9999(path) as i32,
            )),
        );
    }

    pub unsafe fn GetHost_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::GetHost(rt::same_bytes(p0), p1)
    }

    pub unsafe fn GetUserAgent(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let request = Self::UnwrapRequest(PropertyCallbackInfo::<Value>::Holder::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
        >(info));
        let path: *const basic_string<i8> = StringHttpRequest::UserAgent(request as *mut StringHttpRequest);
        ReturnValue::<Value>::Set_T::<String_>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                PropertyCallbackInfo::<Value>::GetIsolate::<
                    { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                new_string_type::kNormal,
                <basic_string<i8>>::__Cr_length_const_f9999(path) as i32,
            )),
        );
    }

    pub unsafe fn GetUserAgent_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::GetUserAgent(rt::same_bytes(p0), p1)
    }

    /// Constructs the template that describes the JavaScript wrapper
    /// type for requests.
    pub unsafe fn MakeRequestTemplate(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, isolate);
        let _handle_scope = rt::guard(handle_scope);
        let result = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::SetInternalFieldCount(Local::<ObjectTemplate>::op_arrow(&raw const result), 1);
        // Add accessors for each of the fields of the request.
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const result) as *mut Template,
            Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                isolate,
                c"path".as_ptr() as *const [i8; 5],
                new_string_type::kInternalized,
            )),
            Some(Self::GetPath_plain),
            None,
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const result) as *mut Template,
            Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<9, 9>(
                isolate,
                c"referrer".as_ptr() as *const [i8; 9],
                new_string_type::kInternalized,
            )),
            Some(Self::GetReferrer_plain),
            None,
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const result) as *mut Template,
            Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                isolate,
                c"host".as_ptr() as *const [i8; 5],
                new_string_type::kInternalized,
            )),
            Some(Self::GetHost_plain),
            None,
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const result) as *mut Template,
            Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<10, 10>(
                isolate,
                c"userAgent".as_ptr() as *const [i8; 10],
                new_string_type::kInternalized,
            )),
            Some(Self::GetUserAgent_plain),
            None,
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        // Again, return the result through the current handle scope.
        EscapableHandleScope::Escape::<ObjectTemplate>(handle_scope, result)
    }
}

impl HttpRequestProcessor {
    // --- Test ---

    pub unsafe fn Log(event: *const i8) { rt::printf(c"Logged: %s\n".as_ptr(), rt::va!(event)); }
}

/// *
/// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequest {
    pub base: HttpRequest,
    pub path_: basic_string<i8>,
    pub referrer_: basic_string<i8>,
    pub host_: basic_string<i8>,
    pub user_agent_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequest_vtable {
    pub destroy: unsafe fn(*mut StringHttpRequest),
    pub delete: unsafe fn(*mut StringHttpRequest),
    pub Path: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
    pub Referrer: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
    pub Host: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
    pub UserAgent: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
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
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).user_agent_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).host_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).referrer_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).path_);
        HttpRequest::dtor(this as *mut HttpRequest);
    }

    #[inline]
    pub unsafe fn Path(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).path_ }

    #[inline]
    pub unsafe fn Referrer(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).referrer_ }

    #[inline]
    pub unsafe fn Host(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).host_ }

    #[inline]
    pub unsafe fn UserAgent(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).user_agent_ }

    pub unsafe fn ctor(
        this: *mut Self,
        path: *const basic_string<i8>,
        referrer: *const basic_string<i8>,
        host: *const basic_string<i8>,
        user_agent: *const basic_string<i8>,
    ) {
        *(this as *mut HttpRequest) = HttpRequest::new();
        (*this).base.vptr = &raw const StringHttpRequest_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).path_, path);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).referrer_, referrer);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).host_, host);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).user_agent_, user_agent);
    }
}

pub unsafe fn ParseOptions(
    argc: i32,
    argv: *mut *mut i8,
    options: *mut map_string_string,
    file: *mut basic_string<i8>,
) {
    for i in 1..argc {
        rt::local!(arg, basic_string<i8>);
        <basic_string<i8>>::ctor_0(arg, *argv.offset(i as isize), rt::zeroed!(allocator<i8>));
        let _arg = rt::guard(arg);
        let index = <basic_string<i8>>::find(arg, b'=' as i8, 0);
        if index == usize::MAX {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(file, arg);
        } else {
            let mut key = rt::room!(basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(&raw mut key, arg, 0, index);
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                &raw mut value,
                arg,
                index.wrapping_add(1),
                usize::MAX,
            );
            let _value = rt::guard(&raw mut value);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                map_string_string::__Cr_op_index_string_ref_b441d(options, &raw const key),
                &raw const value,
            );
        }
    }
}

/// Reads a file into a v8 string.
pub unsafe fn ReadFile(isolate: *mut Isolate, name: *const basic_string<i8>) -> MaybeLocal<String_> {
    let file = fopen(<basic_string<i8>>::__Cr_c_str_const_e0295(name), c"rb".as_ptr());
    if file.is_null() {
        return MaybeLocal::<String_>::new();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    let mut chars =
        unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(size.wrapping_add(1), 0)) as *mut i8);
    let _chars = rt::guard(&raw mut chars);
    *chars.get().add(size) = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.get().add(i) as *mut rt::c_void, 1, size.wrapping_sub(i), file));
        if ferror(file) != 0 {
            fclose(file);
            return MaybeLocal::<String_>::new();
        }
    }
    fclose(file);
    let result = String_::NewFromUtf8(isolate, chars.get(), new_string_type::kNormal, size as i32);
    result
}

pub const kSampleSize: i32 = 6;

pub static kSampleRequests: rt::Global<[StringHttpRequest; kSampleSize as usize]> = rt::Global::zeroed();

pub unsafe fn start_kSampleRequests() {
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_9, basic_string<i8>);
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_11, basic_string<i8>);
        rt::temp!(t_12, basic_string<i8>);
        rt::temp!(t_13, basic_string<i8>);
        rt::temp!(t_14, basic_string<i8>);
        rt::temp!(t_15, basic_string<i8>);
        rt::temp!(t_16, basic_string<i8>);
        rt::temp!(t_17, basic_string<i8>);
        rt::temp!(t_18, basic_string<i8>);
        rt::temp!(t_19, basic_string<i8>);
        rt::temp!(t_20, basic_string<i8>);
        rt::temp!(t_21, basic_string<i8>);
        rt::temp!(t_22, basic_string<i8>);
        rt::temp!(t_23, basic_string<i8>);
        rt::temp!(t_24, basic_string<i8>);
        rt::temp!(t_25, basic_string<i8>);
        let a_1 = kSampleRequests.p() as *mut StringHttpRequest;
        <basic_string<i8>>::ctor_0(t_2.p(), c"/process.cc".as_ptr(), rt::zeroed!(allocator<i8>));
        StringHttpRequest::ctor(
            a_1,
            t_2.live(),
            {
                <basic_string<i8>>::ctor_0(t_3.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"google.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_5.p(), c"firefox".as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(1),
            {
                <basic_string<i8>>::ctor_0(t_6.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_6.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_7.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_7.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_8.p(), c"google.net".as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_9.p(), c"firefox".as_ptr(), rt::zeroed!(allocator<i8>));
                t_9.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(2),
            {
                <basic_string<i8>>::ctor_0(t_10.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_11.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_11.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_12.p(), c"google.org".as_ptr(), rt::zeroed!(allocator<i8>));
                t_12.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_13.p(), c"safari".as_ptr(), rt::zeroed!(allocator<i8>));
                t_13.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(3),
            {
                <basic_string<i8>>::ctor_0(t_14.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_14.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_15.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_15.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_16.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_16.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_17.p(), c"ie".as_ptr(), rt::zeroed!(allocator<i8>));
                t_17.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(4),
            {
                <basic_string<i8>>::ctor_0(t_18.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_18.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_19.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_19.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_20.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_20.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_21.p(), c"safari".as_ptr(), rt::zeroed!(allocator<i8>));
                t_21.live()
            },
        );
        StringHttpRequest::ctor(
            a_1.add(5),
            {
                <basic_string<i8>>::ctor_0(t_22.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_22.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_23.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_23.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_24.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_24.live()
            },
            {
                <basic_string<i8>>::ctor_0(t_25.p(), c"firefox".as_ptr(), rt::zeroed!(allocator<i8>));
                t_25.live()
            },
        );
    }
    rt::at_exit!(kSampleRequests.p());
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
    let mut i = map_string_string::begin::<
        __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    >(m);
    while __Cr_op_ne_T_T_c0603::<
        basic_string<i8>,
        basic_string<i8>,
        __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    >(
        i,
        map_string_string::end::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(m),
    ) {
        {
            rt::local!(entry, pair_const_string_const_string);
            pair_const_string_const_string::ctor_const_string_string_0(
                entry,
                __map_iterator::<__tree_iterator_af2b>::__Cr_op_deref_const_c8ca7(&raw const i),
            );
            let _entry = rt::guard(entry);
            rt::printf(
                c"%s: %s\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*entry).first),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*entry).second)
                ),
            );
        }
        __map_iterator::<__tree_iterator_af2b>::op_post_inc(&raw mut i, 0);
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
        __Cr_unique_ptr_TracingController_f7ec3::new_157(),
        priority_mode::kDontApply,
    );
    let _platform = rt::guard(&raw mut platform);
    V8::InitializePlatform(platform.get());
    V8::Initialize();
    rt::local!(options, map_string_string);
    map_string_string::ctor(options);
    let _options = rt::guard(options);
    rt::local!(file, basic_string<i8>);
    <basic_string<i8>>::ctor(file);
    let _file = rt::guard(file);
    ParseOptions(argc, argv, options, file);
    if <basic_string<i8>>::__Cr_empty_const_672c8(file) {
        rt::fprintf(*stderr.p(), c"No script was specified.\n".as_ptr(), rt::va!());
        return 1;
    }
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
    let isolate = Isolate::New(create_params);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut source = Local::<String_>::new();
    if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(&ReadFile(isolate, file), &raw mut source) {
        rt::fprintf(
            *stderr.p(),
            c"Error reading '%s'.\n".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(file)),
        );
        return 1;
    }
    let mut processor = JsHttpRequestProcessor::new(isolate, source);
    let _processor = rt::guard(&raw mut processor);
    rt::local!(output, map_string_string);
    map_string_string::ctor(output);
    let _output = rt::guard(output);
    if !JsHttpRequestProcessor::Initialize(&raw mut processor, options, output) {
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
    PrintMap(output);
    0
}
