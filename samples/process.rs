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
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Boolean, Name, NewStringType, String, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Signature,
    Template, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::map::{MapStringBasicStringString, __map_iterator, eq, ne};
use crate::lib::memory::{UniquePtrI8Array, UniquePtrPlatform, UniquePtrTracingController, allocator};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};

// These interfaces represent an existing request processing interface.
// The idea is to imagine a real application that uses these interfaces
// and then add scripting capabilities that allow you to interact with
// the objects through JavaScript.

/// *
/// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequest {
    pub vptr: *const rt::Table,
}

impl HttpRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const HTTP_REQUEST_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestVtable {
    pub destroy: unsafe fn(*mut HttpRequest),
    pub delete: unsafe fn(*mut HttpRequest),
    pub path: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
    pub referrer: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
    pub host: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
    pub user_agent: unsafe fn(*mut HttpRequest) -> *const basic_string<i8>,
}

pub static HTTP_REQUEST_VTABLE: rt::Const<(rt::VTable<HttpRequestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HttpRequestVtable {
        destroy: HttpRequest::destroy,
        delete: |p0| unsafe {
            HttpRequest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        path: |p0| rt::pure_virtual(),
        referrer: |p0| rt::pure_virtual(),
        host: |p0| rt::pure_virtual(),
        user_agent: |p0| rt::pure_virtual(),
    },
},));

/// *
/// The abstract superclass of http request processors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestProcessor {
    pub vptr: *const rt::Table,
}

impl HttpRequestProcessor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const HTTP_REQUEST_PROCESSOR_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestProcessorVtable {
    pub destroy: unsafe fn(*mut HttpRequestProcessor),
    pub delete: unsafe fn(*mut HttpRequestProcessor),
    pub initialize:
        unsafe fn(*mut HttpRequestProcessor, *mut MapStringBasicStringString, *mut MapStringBasicStringString) -> bool,
    pub process: unsafe fn(*mut HttpRequestProcessor, *mut HttpRequest) -> bool,
}

pub static HTTP_REQUEST_PROCESSOR_VTABLE: rt::Const<(rt::VTable<HttpRequestProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HttpRequestProcessorVtable {
            destroy: HttpRequestProcessor::destroy,
            delete: |p0| unsafe {
                HttpRequestProcessor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            initialize: |p0, p1, p2| rt::pure_virtual(),
            process: |p0, p1| rt::pure_virtual(),
        },
    },));

/// *
/// An http request processor that is scriptable using JavaScript.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsHttpRequestProcessor {
    pub base: HttpRequestProcessor,
    pub isolate: *mut Isolate,
    pub script: Local<String>,
    pub context: Global<Context>,
    pub process: Global<Function>,
}

impl JsHttpRequestProcessor {
    /// Creates a new processor that processes requests by invoking the
    /// Process function of the JavaScript script given as an argument.
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, script: Local<String>) -> Self {
        let mut this = Self {
            base: HttpRequestProcessor::new(),
            isolate,
            script,
            context: Global::<Context>::new(),
            process: Global::<Function>::new(),
        };
        this.base.vptr = &raw const JS_HTTP_REQUEST_PROCESSOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsHttpRequestProcessorVtable {
    pub destroy: unsafe fn(*mut JsHttpRequestProcessor),
    pub delete: unsafe fn(*mut JsHttpRequestProcessor),
    pub initialize: unsafe fn(
        *mut JsHttpRequestProcessor,
        *mut MapStringBasicStringString,
        *mut MapStringBasicStringString,
    ) -> bool,
    pub process: unsafe fn(*mut JsHttpRequestProcessor, *mut HttpRequest) -> bool,
}

impl rt::Destroy for JsHttpRequestProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsHttpRequestProcessor) { JsHttpRequestProcessor::destroy(this) }
}

pub static JS_HTTP_REQUEST_PROCESSOR_VTABLE: rt::Const<(rt::VTable<JsHttpRequestProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JsHttpRequestProcessorVtable {
            destroy: JsHttpRequestProcessor::destroy,
            delete: |p0| unsafe {
                JsHttpRequestProcessor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            initialize: JsHttpRequestProcessor::initialize,
            process: JsHttpRequestProcessor::process,
        },
    },));

// -------------------------
// --- P r o c e s s o r ---
// -------------------------

pub unsafe fn log_callback(info: *const FunctionCallbackInfo<Value>) {
    if FunctionCallbackInfo::<Value>::length(info) < 1 {
        return;
    }
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let arg = FunctionCallbackInfo::<Value>::index(info, 0);
    rt::object!(value = Utf8Value::construct(isolate, arg));
    HttpRequestProcessor::log(Utf8Value::deref(value));
}

impl JsHttpRequestProcessor {
    /// Execute the script and fetch the Process method.
    pub unsafe fn initialize(
        this: *mut Self,
        opts: *mut MapStringBasicStringString,
        output: *mut MapStringBasicStringString,
    ) -> bool {
        // Create a handle scope to hold the temporary references.
        let _handle_scope = rt::scoped(HandleScope::new(Self::get_isolate(this)));
        // Create a template for the global object where we set the
        // built-in global functions.
        let global = ObjectTemplate::make(Self::get_isolate(this), Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Self::get_isolate(this),
            c"log".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                Self::get_isolate(this),
                Some(log_callback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // Each processor gets its own context so different processors don't
        // affect each other. Context::New returns a persistent handle which
        // is what we need for the reference to remain after we return from
        // this method. That persistent handle has to be disposed in the
        // destructor.
        let context = Context::make(
            Self::get_isolate(this),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            Self::get_isolate(this),
            &raw const context,
        );
        // Enter the new context so all the following operations take place
        // within it.
        rt::object!(context_scope = ContextScope::construct(context));
        // Make the options mapping available within the context
        if !Self::install_maps(this, opts, output) {
            return false;
        }
        // Compile and run the script
        if !Self::execute_script(this, (*this).script) {
            return false;
        }
        // The script compiled and ran correctly.  Now we fetch out the
        // Process function from the global object.
        let process_name = String::new_from_utf8_literal_with_type::<8, 8>(
            Self::get_isolate(this),
            rt::literal(b"Process\0"),
            NewStringType::Normal,
        );
        let mut process_val = Local::<Value>::new();
        // If there is no Process function, or if it is not a function,
        // bail out
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(process_name),
            ),
            &raw mut process_val,
        ) || !Value::is_function(Local::<Value>::arrow(&raw const process_val))
        {
            return false;
        }
        // It is a function; cast it to a Function
        let process_fun = process_val.as_function();
        // Store the function in a Global handle, since we also want
        // that to remain after this call returns
        PersistentBase::<Function>::reset_with_isolate(
            &raw mut (*this).process.base,
            Self::get_isolate(this),
            &raw const process_fun,
        );
        // All done; all went well
        true
    }

    /// Execute the script associated with this processor and extract the
    /// Process function.  Returns true if this succeeded, otherwise false.
    pub unsafe fn execute_script(this: *mut Self, script: Local<String>) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(Self::get_isolate(this)));
        // We're just about to compile the script; set up an error handler to
        // catch any exceptions the script might throw.
        rt::object!(try_catch = TryCatch::construct(Self::get_isolate(this)));
        let context = Isolate::get_current_context(Self::get_isolate(this));
        // Compile the script and check for errors.
        let mut compiled_script = Local::<Script>::new();
        if !MaybeLocal::<Script>::to_local(
            &Script::compile(context, script, std::ptr::null_mut::<ScriptOrigin>()),
            &raw mut compiled_script,
        ) {
            rt::object!(error = Utf8Value::construct(Self::get_isolate(this), TryCatch::exception(try_catch)));
            HttpRequestProcessor::log(Utf8Value::deref(error));
            // The script failed to compile; bail out.
            return false;
        }
        // Run the script!
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Script::run(Local::<Script>::arrow(&raw const compiled_script), context),
            &raw mut result,
        ) {
            // The TryCatch above is still in effect and will have caught the error.
            rt::object!(error = Utf8Value::construct(Self::get_isolate(this), TryCatch::exception(try_catch)));
            HttpRequestProcessor::log(Utf8Value::deref(error));
            // Running the script failed; bail out.
            return false;
        }
        true
    }

    /// Wrap the options and output map in a JavaScript objects and
    /// install it in the global namespace as 'options' and 'output'.
    pub unsafe fn install_maps(
        this: *mut Self,
        opts: *mut MapStringBasicStringString,
        output: *mut MapStringBasicStringString,
    ) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(Self::get_isolate(this)));
        // Wrap the map object in a JavaScript wrapper
        let opts_obj = Self::wrap_map(this, opts);
        let context = Local::<Context>::make_persistent_base(Self::get_isolate(this), &raw const (*this).context.base);
        // Set the options object as a property on the global object.
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<8, 8>(
                Self::get_isolate(this),
                rt::literal(b"options\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local_object(opts_obj),
        ));
        let output_obj = Self::wrap_map(this, output);
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                Self::get_isolate(this),
                rt::literal(b"output\0"),
                NewStringType::Normal,
            )),
            Local::<Value>::from_local_object(output_obj),
        ));
        true
    }

    pub unsafe fn process(this: *mut Self, request: *mut HttpRequest) -> bool {
        // Create a handle scope to keep the temporary object references.
        let _handle_scope = rt::scoped(HandleScope::new(Self::get_isolate(this)));
        let context = Local::<Context>::make_persistent_base(Self::get_isolate(this), &raw const (*this).context.base);
        // Enter this processor's context so all the remaining operations
        // take place there
        rt::object!(context_scope = ContextScope::construct(context));
        // Wrap the C++ request object in a JavaScript wrapper
        let request_obj = Self::wrap_request(this, request);
        // Set up an exception handler before calling the Process function
        rt::object!(try_catch = TryCatch::construct(Self::get_isolate(this)));
        // Invoke the process function, giving the global object as 'this'
        // and one argument, the request.
        let argc: i32 = 1;
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_object(request_obj)];
        let process = Local::<Function>::make_persistent_base(Self::get_isolate(this), &raw const (*this).process.base);
        let mut result = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Function::call(
                Local::<Function>::arrow(&raw const process),
                context,
                Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
                argc,
                &raw mut argv as *mut Local<Value>,
            ),
            &raw mut result,
        ) {
            rt::object!(error = Utf8Value::construct(Self::get_isolate(this), TryCatch::exception(try_catch)));
            HttpRequestProcessor::log(Utf8Value::deref(error));
            return false;
        }
        true
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JS_HTTP_REQUEST_PROCESSOR_VTABLE.0.0.slots as *const rt::Table;
        // Dispose the persistent handles.  When no one else has any
        // references to the objects stored in the handles they will be
        // automatically reclaimed.
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        PersistentBase::<Function>::reset(&raw mut (*this).process.base);
        Global::<Function>::destroy(&raw mut (*this).process);
        Global::<Context>::destroy(&raw mut (*this).context);
        HttpRequestProcessor::destroy(this as *mut HttpRequestProcessor);
    }
}

pub static REQUEST_TEMPLATE: rt::Global<Global<ObjectTemplate>> = rt::Global::zeroed();

pub unsafe fn start_request_template() {
    rt::at_exit!(REQUEST_TEMPLATE.p());
}

pub static MAP_TEMPLATE: rt::Global<Global<ObjectTemplate>> = rt::Global::zeroed();

pub unsafe fn start_map_template() {
    rt::at_exit!(MAP_TEMPLATE.p());
}

// -----------------------------------
// --- A c c e s s i n g   M a p s ---
// -----------------------------------

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const MAP_TAG: u16 = 6;

impl JsHttpRequestProcessor {
    /// Utility methods for wrapping C++ objects as JavaScript objects,
    /// and going back again.
    /// Utility function that wraps a C++ http request object in a
    /// JavaScript object.
    pub unsafe fn wrap_map(this: *mut Self, obj: *mut MapStringBasicStringString) -> Local<Object> {
        // Local scope for temporary handles.
        rt::object!(handle_scope = EscapableHandleScope::construct(Self::get_isolate(this)));
        // Fetch the template for creating JavaScript map wrappers.
        // It only has to be created once, which we do on demand.
        if (*MAP_TEMPLATE.p()).base.base.is_empty() {
            let raw_template = Self::make_map_template(Self::get_isolate(this));
            PersistentBase::<ObjectTemplate>::reset_with_isolate(
                MAP_TEMPLATE.p() as *mut PersistentBase<ObjectTemplate>,
                Self::get_isolate(this),
                &raw const raw_template,
            );
        }
        let templ = Local::<ObjectTemplate>::make_persistent_base(
            Self::get_isolate(this),
            MAP_TEMPLATE.p() as *const PersistentBase<ObjectTemplate>,
        );
        // Create an empty map wrapper.
        let result = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            Isolate::get_current_context(Self::get_isolate(this)),
        ));
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let map_ptr = External::make(Self::get_isolate(this), obj as *mut rt::c_void, MAP_TAG);
        // Store the map pointer in the JavaScript wrapper.
        Object::set_internal_field(
            Local::<Object>::arrow(&raw const result),
            0,
            Local::<Data>::from_local_external(map_ptr),
        );
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        EscapableHandleScope::escape::<Object>(handle_scope, result)
    }

    /// Utility function that extracts the C++ map pointer from a wrapper
    /// object.
    pub unsafe fn unwrap_map(obj: Local<Object>) -> *mut MapStringBasicStringString {
        let field = Object::get_internal_field(Local::<Object>::arrow(&raw const obj), 0).as_value().as_external();
        let ptr = External::value(Local::<External>::arrow(&raw const field), MAP_TAG);
        ptr as *mut MapStringBasicStringString
    }
}

/// Convert a JavaScript string to a std::string.  To not bother too
/// much with string encodings we just use ascii.
pub unsafe fn object_to_string(ret: *mut basic_string<i8>, isolate: *mut Isolate, value: Local<Value>) {
    rt::object!(utf8_value = Utf8Value::construct(isolate, value));
    <basic_string<i8>>::construct_with_s(ret, Utf8Value::deref(utf8_value), rt::zeroed!(allocator<i8>));
}

impl JsHttpRequestProcessor {
    /// Callbacks that access maps
    pub unsafe fn map_get(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        if Value::is_symbol(Local::<Name>::arrow(&raw const name) as *const Value) {
            return Intercepted::No;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::unwrap_map(PropertyCallbackInfo::<Value>::holder(info));
        // Convert the JavaScript string to a std::string.
        rt::object!(
            basic_string<i8>,
            key = object_to_string(
                PropertyCallbackInfo::<Value>::get_isolate(info),
                Local::<Value>::from_local(name.as_string())
            )
        );
        // Look up the value if it exists using the standard STL ideom.
        let iter = MapStringBasicStringString::find_string_basic_string(obj, key);
        // If the key is not present return an empty handle as signal
        if eq::<
            basic_string<i8>,
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        >(iter, MapStringBasicStringString::end_4(obj))
        {
            return Intercepted::No;
        }
        // Otherwise fetch the value and wrap it in a JavaScript string
        let value = &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const iter)).second;
        ReturnValue::<Value>::set_local::<String>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                PropertyCallbackInfo::<Value>::get_isolate(info),
                <basic_string<i8>>::c_str(value),
                NewStringType::Normal,
                <basic_string<i8>>::length(value) as i32,
            )),
        );
        Intercepted::Yes
    }

    pub unsafe fn map_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::map_get(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn map_set(
        name: Local<Name>,
        value_obj: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        if Value::is_symbol(Local::<Name>::arrow(&raw const name) as *const Value) {
            return Intercepted::No;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::unwrap_map(PropertyCallbackInfo::<Boolean>::holder(info));
        // Convert the key and value to std::strings.
        rt::object!(
            basic_string<i8>,
            key = object_to_string(
                PropertyCallbackInfo::<Boolean>::get_isolate(info),
                Local::<Value>::from_local(name.as_string())
            )
        );
        rt::object!(
            basic_string<i8>,
            value = object_to_string(PropertyCallbackInfo::<Boolean>::get_isolate(info), value_obj)
        );
        // Update the map.
        <basic_string<i8>>::assign_str_str_2(MapStringBasicStringString::index_string_basic_string(obj, key), value);
        Intercepted::Yes
    }

    pub unsafe fn map_set_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::map_set(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
    }

    pub unsafe fn make_map_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        rt::object!(handle_scope = EscapableHandleScope::construct(isolate));
        let result = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const result), 1);
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&raw const result),
            &NamedPropertyHandlerConfiguration::new(
                Some(Self::map_get_plain),
                Some(Self::map_set_plain),
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        // Again, return the result through the current handle scope.
        EscapableHandleScope::escape::<ObjectTemplate>(handle_scope, result)
    }
}

// -------------------------------------------
// --- A c c e s s i n g   R e q u e s t s ---
// -------------------------------------------

pub const HTTP_REQUEST_TAG: u16 = 7;

impl JsHttpRequestProcessor {
    /// *
    /// Utility function that wraps a C++ http request object in a
    /// JavaScript object.
    pub unsafe fn wrap_request(this: *mut Self, request: *mut HttpRequest) -> Local<Object> {
        // Local scope for temporary handles.
        rt::object!(handle_scope = EscapableHandleScope::construct(Self::get_isolate(this)));
        // Fetch the template for creating JavaScript http request wrappers.
        // It only has to be created once, which we do on demand.
        if (*REQUEST_TEMPLATE.p()).base.base.is_empty() {
            let raw_template = Self::make_request_template(Self::get_isolate(this));
            PersistentBase::<ObjectTemplate>::reset_with_isolate(
                REQUEST_TEMPLATE.p() as *mut PersistentBase<ObjectTemplate>,
                Self::get_isolate(this),
                &raw const raw_template,
            );
        }
        let templ = Local::<ObjectTemplate>::make_persistent_base(
            Self::get_isolate(this),
            REQUEST_TEMPLATE.p() as *const PersistentBase<ObjectTemplate>,
        );
        // Create an empty http request wrapper.
        let result = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            Isolate::get_current_context(Self::get_isolate(this)),
        ));
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let request_ptr = External::make(Self::get_isolate(this), request as *mut rt::c_void, HTTP_REQUEST_TAG);
        // Store the request pointer in the JavaScript wrapper.
        Object::set_internal_field(
            Local::<Object>::arrow(&raw const result),
            0,
            Local::<Data>::from_local_external(request_ptr),
        );
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        EscapableHandleScope::escape::<Object>(handle_scope, result)
    }

    /// *
    /// Utility function that extracts the C++ http request object from a
    /// wrapper object.
    pub unsafe fn unwrap_request(obj: Local<Object>) -> *mut HttpRequest {
        let field = Object::get_internal_field(Local::<Object>::arrow(&raw const obj), 0).as_value().as_external();
        let ptr = External::value(Local::<External>::arrow(&raw const field), HTTP_REQUEST_TAG);
        ptr as *mut HttpRequest
    }

    /// Callbacks that access the individual fields of request objects.
    pub unsafe fn get_path(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        // Extract the C++ request object from the JavaScript wrapper.
        let request = Self::unwrap_request(PropertyCallbackInfo::<Value>::holder(info));
        // Fetch the path.
        let path: *const basic_string<i8> = StringHttpRequest::path(request as *mut StringHttpRequest);
        // Wrap the result in a JavaScript string and return it.
        ReturnValue::<Value>::set_local::<String>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                PropertyCallbackInfo::<Value>::get_isolate(info),
                <basic_string<i8>>::c_str(path),
                NewStringType::Normal,
                <basic_string<i8>>::length(path) as i32,
            )),
        );
    }

    pub unsafe fn get_path_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_path(rt::same_bytes(p0), p1)
    }

    pub unsafe fn get_referrer(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let request = Self::unwrap_request(PropertyCallbackInfo::<Value>::holder(info));
        let path: *const basic_string<i8> = StringHttpRequest::referrer(request as *mut StringHttpRequest);
        ReturnValue::<Value>::set_local::<String>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                PropertyCallbackInfo::<Value>::get_isolate(info),
                <basic_string<i8>>::c_str(path),
                NewStringType::Normal,
                <basic_string<i8>>::length(path) as i32,
            )),
        );
    }

    pub unsafe fn get_referrer_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_referrer(rt::same_bytes(p0), p1)
    }

    pub unsafe fn get_host(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let request = Self::unwrap_request(PropertyCallbackInfo::<Value>::holder(info));
        let path: *const basic_string<i8> = StringHttpRequest::host(request as *mut StringHttpRequest);
        ReturnValue::<Value>::set_local::<String>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                PropertyCallbackInfo::<Value>::get_isolate(info),
                <basic_string<i8>>::c_str(path),
                NewStringType::Normal,
                <basic_string<i8>>::length(path) as i32,
            )),
        );
    }

    pub unsafe fn get_host_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_host(rt::same_bytes(p0), p1)
    }

    pub unsafe fn get_user_agent(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let request = Self::unwrap_request(PropertyCallbackInfo::<Value>::holder(info));
        let path: *const basic_string<i8> = StringHttpRequest::user_agent(request as *mut StringHttpRequest);
        ReturnValue::<Value>::set_local::<String>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                PropertyCallbackInfo::<Value>::get_isolate(info),
                <basic_string<i8>>::c_str(path),
                NewStringType::Normal,
                <basic_string<i8>>::length(path) as i32,
            )),
        );
    }

    pub unsafe fn get_user_agent_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_user_agent(rt::same_bytes(p0), p1)
    }

    /// Constructs the template that describes the JavaScript wrapper
    /// type for requests.
    pub unsafe fn make_request_template(isolate: *mut Isolate) -> Local<ObjectTemplate> {
        rt::object!(handle_scope = EscapableHandleScope::construct(isolate));
        let result = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const result), 1);
        // Add accessors for each of the fields of the request.
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const result) as *mut Template,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                rt::literal(b"path\0"),
                NewStringType::Internalized,
            )),
            Some(Self::get_path_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const result) as *mut Template,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                rt::literal(b"referrer\0"),
                NewStringType::Internalized,
            )),
            Some(Self::get_referrer_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const result) as *mut Template,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                rt::literal(b"host\0"),
                NewStringType::Internalized,
            )),
            Some(Self::get_host_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const result) as *mut Template,
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                rt::literal(b"userAgent\0"),
                NewStringType::Internalized,
            )),
            Some(Self::get_user_agent_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        // Again, return the result through the current handle scope.
        EscapableHandleScope::escape::<ObjectTemplate>(handle_scope, result)
    }
}

impl HttpRequestProcessor {
    // --- Test ---

    pub unsafe fn log(event: *const i8) { rt::printf(c"Logged: %s\n".as_ptr(), rt::va!(event)); }
}

/// *
/// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequest {
    pub base: HttpRequest,
    pub path: basic_string<i8>,
    pub referrer: basic_string<i8>,
    pub host: basic_string<i8>,
    pub user_agent: basic_string<i8>,
}

impl StringHttpRequest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const STRING_HTTP_REQUEST_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).user_agent);
        <basic_string<i8>>::destroy(&raw mut (*this).host);
        <basic_string<i8>>::destroy(&raw mut (*this).referrer);
        <basic_string<i8>>::destroy(&raw mut (*this).path);
        HttpRequest::destroy(this as *mut HttpRequest);
    }

    #[inline]
    pub unsafe fn path(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).path }

    #[inline]
    pub unsafe fn referrer(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).referrer }

    #[inline]
    pub unsafe fn host(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).host }

    #[inline]
    pub unsafe fn user_agent(this: *mut Self) -> *const basic_string<i8> { &raw const (*this).user_agent }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequestVtable {
    pub destroy: unsafe fn(*mut StringHttpRequest),
    pub delete: unsafe fn(*mut StringHttpRequest),
    pub path: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
    pub referrer: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
    pub host: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
    pub user_agent: unsafe fn(*mut StringHttpRequest) -> *const basic_string<i8>,
}

impl rt::Destroy for StringHttpRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringHttpRequest) { StringHttpRequest::destroy(this) }
}

pub static STRING_HTTP_REQUEST_VTABLE: rt::Const<(rt::VTable<StringHttpRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringHttpRequestVtable {
            destroy: StringHttpRequest::destroy,
            delete: |p0| unsafe {
                StringHttpRequest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            path: StringHttpRequest::path,
            referrer: StringHttpRequest::referrer,
            host: StringHttpRequest::host,
            user_agent: StringHttpRequest::user_agent,
        },
    },));

impl StringHttpRequest {
    pub unsafe fn construct(
        this: *mut Self,
        path: *const basic_string<i8>,
        referrer: *const basic_string<i8>,
        host: *const basic_string<i8>,
        user_agent: *const basic_string<i8>,
    ) {
        *(this as *mut HttpRequest) = HttpRequest::new();
        (*this).base.vptr = &raw const STRING_HTTP_REQUEST_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_copy(&raw mut (*this).path, path);
        <basic_string<i8>>::construct_copy(&raw mut (*this).referrer, referrer);
        <basic_string<i8>>::construct_copy(&raw mut (*this).host, host);
        <basic_string<i8>>::construct_copy(&raw mut (*this).user_agent, user_agent);
    }
}

pub unsafe fn parse_options(
    argc: i32,
    argv: *mut *mut i8,
    options: *mut MapStringBasicStringString,
    file: *mut basic_string<i8>,
) {
    for i in 1..argc {
        rt::object!(
            basic_string<i8>,
            arg = <basic_string<i8>>::construct_with_s(*argv.offset(i as isize), rt::zeroed!(allocator<i8>))
        );
        let index = <basic_string<i8>>::find_2(arg, b'=' as i8, 0);
        if index == usize::MAX {
            <basic_string<i8>>::assign_str_str_2(file, arg);
        } else {
            let mut key = rt::room!(basic_string<i8>);
            <basic_string<i8>>::substr(&raw mut key, arg, 0, index);
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            <basic_string<i8>>::substr(&raw mut value, arg, index + 1, usize::MAX);
            let _value = rt::guard(&raw mut value);
            <basic_string<i8>>::assign_str_str_2(
                MapStringBasicStringString::index_string_basic_string(options, &raw const key),
                &raw const value,
            );
        }
    }
}

/// Reads a file into a v8 string.
pub unsafe fn read_file(isolate: *mut Isolate, name: *const basic_string<i8>) -> MaybeLocal<String> {
    let file = fopen(<basic_string<i8>>::c_str(name), c"rb".as_ptr());
    if file.is_null() {
        return MaybeLocal::new();
    }
    fseek(file, 0, 2);
    let size = ftell(file) as usize;
    rewind(file);
    rt::scoped!(
        UniquePtrI8Array,
        chars = UniquePtrI8Array::with_ptr(rt::operator_new(rt::array_size::<i8>(size.wrapping_add(1), 0)) as *mut i8)
    );
    *chars.get().add(size) = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.get().add(i) as *mut rt::c_void, 1, size.wrapping_sub(i), file));
        if ferror(file) != 0 {
            fclose(file);
            return MaybeLocal::new();
        }
    }
    fclose(file);
    let result = String::new_from_utf8(isolate, chars.get(), NewStringType::Normal, size as i32);
    result
}

pub const SAMPLE_SIZE: i32 = 6;

pub static SAMPLE_REQUESTS: rt::Global<[StringHttpRequest; SAMPLE_SIZE as usize]> = rt::Global::zeroed();

pub unsafe fn start_sample_requests() {
    {
        rt::temp!(t, basic_string<i8>);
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
        let a = SAMPLE_REQUESTS.p() as *mut StringHttpRequest;
        <basic_string<i8>>::construct_with_s(t.p(), c"/process.cc".as_ptr(), rt::zeroed!(allocator<i8>));
        StringHttpRequest::construct(
            a,
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"google.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_4.p(), c"firefox".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
        );
        StringHttpRequest::construct(
            a.add(1),
            {
                <basic_string<i8>>::construct_with_s(t_5.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_6.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_6.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_7.p(), c"google.net".as_ptr(), rt::zeroed!(allocator<i8>));
                t_7.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_8.p(), c"firefox".as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            },
        );
        StringHttpRequest::construct(
            a.add(2),
            {
                <basic_string<i8>>::construct_with_s(t_9.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_9.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_10.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_11.p(), c"google.org".as_ptr(), rt::zeroed!(allocator<i8>));
                t_11.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_12.p(), c"safari".as_ptr(), rt::zeroed!(allocator<i8>));
                t_12.live()
            },
        );
        StringHttpRequest::construct(
            a.add(3),
            {
                <basic_string<i8>>::construct_with_s(t_13.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_13.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_14.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_14.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_15.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_15.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_16.p(), c"ie".as_ptr(), rt::zeroed!(allocator<i8>));
                t_16.live()
            },
        );
        StringHttpRequest::construct(
            a.add(4),
            {
                <basic_string<i8>>::construct_with_s(t_17.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_17.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_18.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_18.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_19.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_19.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_20.p(), c"safari".as_ptr(), rt::zeroed!(allocator<i8>));
                t_20.live()
            },
        );
        StringHttpRequest::construct(
            a.add(5),
            {
                <basic_string<i8>>::construct_with_s(t_21.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                t_21.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_22.p(), c"localhost".as_ptr(), rt::zeroed!(allocator<i8>));
                t_22.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_23.p(), c"yahoo.com".as_ptr(), rt::zeroed!(allocator<i8>));
                t_23.live()
            },
            {
                <basic_string<i8>>::construct_with_s(t_24.p(), c"firefox".as_ptr(), rt::zeroed!(allocator<i8>));
                t_24.live()
            },
        );
    }
    rt::at_exit!(SAMPLE_REQUESTS.p());
}

pub unsafe fn process_entries(
    isolate: *mut Isolate,
    platform: *mut Platform,
    processor: *mut HttpRequestProcessor,
    count: i32,
    reqs: *mut StringHttpRequest,
) -> bool {
    for i in 0..count {
        let result: bool = JsHttpRequestProcessor::process(
            processor as *mut JsHttpRequestProcessor,
            reqs.offset(i as isize) as *mut HttpRequest,
        );
        while pump_message_loop(platform, isolate, MessageLoopBehavior::DoNotWait) {}
        if !result {
            return false;
        }
    }
    true
}

pub unsafe fn print_map(m: *mut MapStringBasicStringString) {
    let mut i = MapStringBasicStringString::begin_4(m);
    while ne::<
        basic_string<i8>,
        basic_string<i8>,
        __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
    >(i, MapStringBasicStringString::end_4(m))
    {
        {
            rt::object!(
                entry = PairStringBasicStringConstStringBasicStringConst::construct_from_string(__map_iterator::<
                    TreeIteratorStringBasicStringConst,
                >::deref(
                    &raw const i
                ))
            );
            rt::printf(
                c"%s: %s\n".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(&raw const (*entry).first),
                    <basic_string<i8>>::c_str(&raw const (*entry).second)
                ),
            );
        }
        __map_iterator::<TreeIteratorStringBasicStringConst>::post_inc(&raw mut i, 0);
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    if !V8::initialize_icu_default_location(*argv.add(0), std::ptr::null::<i8>()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".as_ptr(), rt::va!());
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(
        UniquePtrPlatform,
        platform = new_default_platform(
            0,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply
        )
    );
    V8::initialize_platform(platform.get());
    V8::initialize();
    rt::object!(options = MapStringBasicStringString::construct());
    rt::object!(basic_string<i8>, file = <basic_string<i8>>::construct());
    parse_options(argc, argv, options, file);
    if <basic_string<i8>>::empty(file) {
        rt::fprintf(*stderr.p(), c"No script was specified.\n".as_ptr(), rt::va!());
        return 1;
    }
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut source = Local::<String>::new();
    if !MaybeLocal::<String>::to_local(&read_file(isolate, file), &raw mut source) {
        rt::fprintf(*stderr.p(), c"Error reading '%s'.\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(file)));
        return 1;
    }
    rt::scoped!(JsHttpRequestProcessor, processor = JsHttpRequestProcessor::new(isolate, source));
    rt::object!(output = MapStringBasicStringString::construct());
    if !JsHttpRequestProcessor::initialize(&raw mut processor, options, output) {
        rt::fprintf(*stderr.p(), c"Error initializing processor.\n".as_ptr(), rt::va!());
        return 1;
    }
    if !process_entries(
        isolate,
        platform.get(),
        &raw mut processor as *mut HttpRequestProcessor,
        SAMPLE_SIZE,
        SAMPLE_REQUESTS.p() as *mut StringHttpRequest,
    ) {
        return 1;
    }
    print_map(output);
    0
}
