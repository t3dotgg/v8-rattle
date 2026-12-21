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

use std::ptr;
use crate::imports::{fclose, ferror, fopen, fseek, ftell, rewind, stderr};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{Boolean, Name, NewStringType, String, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::map::{MapStringBasicStringString, eq, ne};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};
use rt::{Place as _, Ptr, Text as _};

// These interfaces represent an existing request processing interface.
// The idea is to imagine a real application that uses these interfaces
// and then add scripting capabilities that allow you to interact with
// the objects through JavaScript.

/// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequest {
    pub vptr: Ptr<rt::Table>,
}

impl HttpRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HTTP_REQUEST_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestVtable {
    pub destroy: unsafe fn(*mut HttpRequest),
    pub delete: unsafe fn(*mut HttpRequest),
    pub path: unsafe fn(*mut HttpRequest) -> *const string,
    pub referrer: unsafe fn(*mut HttpRequest) -> *const string,
    pub host: unsafe fn(*mut HttpRequest) -> *const string,
    pub user_agent: unsafe fn(*mut HttpRequest) -> *const string,
}

pub static HTTP_REQUEST_VTABLE: rt::Const<(rt::VTable<HttpRequestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HttpRequestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        path: |p0| rt::pure_virtual(),
        referrer: |p0| rt::pure_virtual(),
        host: |p0| rt::pure_virtual(),
        user_agent: |p0| rt::pure_virtual(),
    },
},));

/// The abstract superclass of http request processors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpRequestProcessor {
    pub vptr: Ptr<rt::Table>,
}

impl HttpRequestProcessor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HTTP_REQUEST_PROCESSOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
        type_info: ptr::null(),
        slots: HttpRequestProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            initialize: |p0, p1, p2| rt::pure_virtual(),
            process: |p0, p1| rt::pure_virtual(),
        },
    },));

/// An http request processor that is scriptable using JavaScript.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsHttpRequestProcessor {
    pub base: HttpRequestProcessor,
    pub isolate: Ptr<Isolate>,
    pub script: Local<String>,
    pub context: Global<Context>,
    pub process: Global<Function>,
}

rt::derives!(JsHttpRequestProcessor, base: HttpRequestProcessor);

impl JsHttpRequestProcessor {
    /// Creates a new processor that processes requests by invoking the
    /// Process function of the JavaScript script given as an argument.
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, script: Local<String>) -> Self {
        let mut this =
            Self { base: HttpRequestProcessor::new(), isolate, script, context: Global::new(), process: Global::new() };
        this.vptr = Ptr::new(rt::table!(JS_HTTP_REQUEST_PROCESSOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }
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
    unsafe fn destroy(this: *mut JsHttpRequestProcessor) { JsHttpRequestProcessor::destroy(&*this) }
}

pub static JS_HTTP_REQUEST_PROCESSOR_VTABLE: rt::Const<(rt::VTable<JsHttpRequestProcessorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JsHttpRequestProcessorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            initialize: |p0, p1, p2| unsafe { (*p0).initialize(Ptr::new(p1), Ptr::new(p2)) },
            process: |p0, p1| unsafe { (*p0).process(Ptr::new(p1)) },
        },
    },));

// -------------------------
// --- P r o c e s s o r ---
// -------------------------

pub unsafe fn log_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    if info.length() < 1 {
        return;
    }
    let isolate = info.get_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let arg = info.index(0);
    rt::object!(value = Utf8Value::construct(isolate, arg));
    HttpRequestProcessor::log((*value).deref_mut());
}

pub unsafe fn log_callback_plain(p0: *const FunctionCallbackInfo<Value>) { log_callback(Ptr::new(p0)) }

impl JsHttpRequestProcessor {
    /// Execute the script and fetch the Process method.
    pub unsafe fn initialize(
        &self,
        opts: Ptr<MapStringBasicStringString>,
        output: Ptr<MapStringBasicStringString>,
    ) -> bool {
        // Create a handle scope to hold the temporary references.
        let _handle_scope = rt::scoped(HandleScope::new(self.get_isolate()));
        // Create a template for the global object where we set the
        // built-in global functions.
        let global = ObjectTemplate::make(self.get_isolate(), Local::new());
        global.set_isolate(
            self.get_isolate(),
            c"log".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.get_isolate(),
                Some(log_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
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
            self.get_isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context.reset_with_isolate(self.get_isolate(), context.p());
        // Enter the new context so all the following operations take place
        // within it.
        rt::object!(context_scope = ContextScope::construct(context));
        // Make the options mapping available within the context
        if !self.install_maps(opts, output) {
            return false;
        }
        // Compile and run the script
        if !self.execute_script(self.script) {
            return false;
        }
        // The script compiled and ran correctly.  Now we fetch out the
        // Process function from the global object.
        let process_name = String::new_from_utf8_literal_with_type::<8, 8>(
            self.get_isolate(),
            Ptr::new(rt::literal(b"Process\0")),
            NewStringType::Normal,
        );
        let mut process_val = Local::<Value>::new();
        // If there is no Process function, or if it is not a function,
        // bail out
        if !context.global().get(context, Local::from_local(process_name)).to_local(process_val.p())
            || !process_val.is_function()
        {
            return false;
        }
        // It is a function; cast it to a Function
        let process_fun = process_val.as_function();
        // Store the function in a Global handle, since we also want
        // that to remain after this call returns
        self.process.reset_with_isolate(self.get_isolate(), process_fun.p());
        // All done; all went well
        true
    }

    /// Execute the script associated with this processor and extract the
    /// Process function.  Returns true if this succeeded, otherwise false.
    pub unsafe fn execute_script(&self, script: Local<String>) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(self.get_isolate()));
        // We're just about to compile the script; set up an error handler to
        // catch any exceptions the script might throw.
        rt::object!(try_catch = TryCatch::construct(self.get_isolate()));
        let context = self.get_isolate().get_current_context();
        // Compile the script and check for errors.
        let mut compiled_script = Local::<Script>::new();
        if !Script::compile(context, script, Ptr::null()).to_local(compiled_script.p()) {
            rt::object!(error = Utf8Value::construct(self.get_isolate(), try_catch.exception()));
            HttpRequestProcessor::log((*error).deref_mut());
            // The script failed to compile; bail out.
            return false;
        }
        // Run the script!
        let mut result = Local::<Value>::new();
        if !compiled_script.run(context).to_local(result.p()) {
            // The TryCatch above is still in effect and will have caught the error.
            rt::object!(error = Utf8Value::construct(self.get_isolate(), try_catch.exception()));
            HttpRequestProcessor::log((*error).deref_mut());
            // Running the script failed; bail out.
            return false;
        }
        true
    }

    /// Wrap the options and output map in a JavaScript objects and
    /// install it in the global namespace as 'options' and 'output'.
    pub unsafe fn install_maps(
        &self,
        opts: Ptr<MapStringBasicStringString>,
        output: Ptr<MapStringBasicStringString>,
    ) -> bool {
        let _handle_scope = rt::scoped(HandleScope::new(self.get_isolate()));
        // Wrap the map object in a JavaScript wrapper
        let opts_obj = self.wrap_map(opts);
        let context = Local::make_persistent_base(self.get_isolate(), self.context.base.p());
        // Set the options object as a property on the global object.
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(String::new_from_utf8_literal_with_type::<8, 8>(
                self.get_isolate(),
                Ptr::new(rt::literal(b"options\0")),
                NewStringType::Normal,
            )),
            Local::from_local_object(opts_obj),
        ))
        .from_just_move();
        let output_obj = self.wrap_map(output);
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(String::new_from_utf8_literal_with_type::<7, 7>(
                self.get_isolate(),
                Ptr::new(rt::literal(b"output\0")),
                NewStringType::Normal,
            )),
            Local::from_local_object(output_obj),
        ))
        .from_just_move();
        true
    }

    pub unsafe fn process(&self, request: Ptr<HttpRequest>) -> bool {
        // Create a handle scope to keep the temporary object references.
        let _handle_scope = rt::scoped(HandleScope::new(self.get_isolate()));
        let context = Local::make_persistent_base(self.get_isolate(), self.context.base.p());
        // Enter this processor's context so all the remaining operations
        // take place there
        rt::object!(context_scope = ContextScope::construct(context));
        // Wrap the C++ request object in a JavaScript wrapper
        let request_obj = self.wrap_request(request);
        // Set up an exception handler before calling the Process function
        rt::object!(try_catch = TryCatch::construct(self.get_isolate()));
        // Invoke the process function, giving the global object as 'this'
        // and one argument, the request.
        let argc: i32 = 1;
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_object(request_obj)];
        let process = Local::make_persistent_base(self.get_isolate(), self.process.base.p());
        let mut result = Local::<Value>::new();
        if !process
            .call(context, Local::from_local_object(context.global()), argc, argv.p().cast())
            .to_local(result.p())
        {
            rt::object!(error = Utf8Value::construct(self.get_isolate(), try_catch.exception()));
            HttpRequestProcessor::log((*error).deref_mut());
            return false;
        }
        true
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JS_HTTP_REQUEST_PROCESSOR_VTABLE));
        // Dispose the persistent handles.  When no one else has any
        // references to the objects stored in the handles they will be
        // automatically reclaimed.
        self.context.reset();
        self.process.reset();
        self.process.destroy();
        self.context.destroy();
        HttpRequestProcessor::destroy(self);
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
    pub unsafe fn wrap_map(&self, obj: Ptr<MapStringBasicStringString>) -> Local<Object> {
        // Local scope for temporary handles.
        rt::object!(handle_scope = EscapableHandleScope::construct(self.get_isolate()));
        // Fetch the template for creating JavaScript map wrappers.
        // It only has to be created once, which we do on demand.
        if MAP_TEMPLATE.p().is_empty() {
            let raw_template = Self::make_map_template(self.get_isolate());
            MAP_TEMPLATE.p().reset_with_isolate(self.get_isolate(), raw_template.p());
        }
        let templ = Local::<ObjectTemplate>::make_persistent_base(self.get_isolate(), MAP_TEMPLATE.p().cast());
        // Create an empty map wrapper.
        let result = Ptr::to(&mut templ.new_instance(self.get_isolate().get_current_context())).to_local_checked();
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let map_ptr = External::make(self.get_isolate(), obj.cast(), MAP_TAG);
        // Store the map pointer in the JavaScript wrapper.
        result.set_internal_field(0, Local::from_local_external(map_ptr));
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        handle_scope.escape(result)
    }

    /// Utility function that extracts the C++ map pointer from a wrapper
    /// object.
    pub unsafe fn unwrap_map(obj: Local<Object>) -> Ptr<MapStringBasicStringString> {
        let field = obj.get_internal_field(0).as_value().as_external();
        let ptr = field.value(MAP_TAG);
        ptr.cast()
    }
}

/// Convert a JavaScript string to a std::string.  To not bother too
/// much with string encodings we just use ascii.
pub unsafe fn object_to_string(ret: Ptr<string>, isolate: Ptr<Isolate>, value: Local<Value>) {
    rt::object!(utf8_value = Utf8Value::construct(isolate, value));
    *ret.m() = string::with_value((*utf8_value).deref_mut(), rt::zeroed!(allocator<i8>));
}

impl JsHttpRequestProcessor {
    /// Callbacks that access maps
    pub unsafe fn map_get(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        if name.is_symbol() {
            return Intercepted::No;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::unwrap_map(info.holder());
        // Convert the JavaScript string to a std::string.
        rt::object!(string, key = object_to_string(info.get_isolate(), Local::<Value>::from_local(name.as_string())));
        // Look up the value if it exists using the standard STL ideom.
        let iter = obj.find_mut_string_basic_string(key);
        // If the key is not present return an empty handle as signal
        if eq(iter, obj.end_mut_2()) {
            return Intercepted::No;
        }
        // Otherwise fetch the value and wrap it in a JavaScript string
        let value = iter.deref().second.p();
        Ptr::to(&mut info.get_return_value()).set_local(
            Ptr::to(&mut String::new_from_utf8(
                info.get_isolate(),
                value.c_str(),
                NewStringType::Normal,
                value.length() as i32,
            ))
            .to_local_checked(),
        );
        Intercepted::Yes
    }

    pub unsafe fn map_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::map_get(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    pub unsafe fn map_set(
        name: Local<Name>,
        value_obj: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) -> Intercepted {
        if name.is_symbol() {
            return Intercepted::No;
        }
        // Fetch the map wrapped by this object.
        let obj = Self::unwrap_map(info.holder());
        // Convert the key and value to std::strings.
        rt::object!(string, key = object_to_string(info.get_isolate(), Local::<Value>::from_local(name.as_string())));
        rt::object!(string, value = object_to_string(info.get_isolate(), value_obj));
        // Update the map.
        obj.index_copy_string_basic_string_2(key).assign_str_str_2(value);
        Intercepted::Yes
    }

    pub unsafe fn map_set_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::map_set(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
    }

    pub unsafe fn make_map_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        rt::object!(handle_scope = EscapableHandleScope::construct(isolate));
        let result = ObjectTemplate::make(isolate, Local::new());
        result.set_internal_field_count(1);
        result.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
            Some(Self::map_get_plain),
            Some(Self::map_set_plain),
            None,
            None,
            None,
            Local::new(),
            property_handler_flags::NONE,
        )));
        // Again, return the result through the current handle scope.
        handle_scope.escape(result)
    }
}

// -------------------------------------------
// --- A c c e s s i n g   R e q u e s t s ---
// -------------------------------------------

pub const HTTP_REQUEST_TAG: u16 = 7;

impl JsHttpRequestProcessor {
    /// Utility function that wraps a C++ http request object in a
    /// JavaScript object.
    pub unsafe fn wrap_request(&self, request: Ptr<HttpRequest>) -> Local<Object> {
        // Local scope for temporary handles.
        rt::object!(handle_scope = EscapableHandleScope::construct(self.get_isolate()));
        // Fetch the template for creating JavaScript http request wrappers.
        // It only has to be created once, which we do on demand.
        if REQUEST_TEMPLATE.p().is_empty() {
            let raw_template = Self::make_request_template(self.get_isolate());
            REQUEST_TEMPLATE.p().reset_with_isolate(self.get_isolate(), raw_template.p());
        }
        let templ = Local::<ObjectTemplate>::make_persistent_base(self.get_isolate(), REQUEST_TEMPLATE.p().cast());
        // Create an empty http request wrapper.
        let result = Ptr::to(&mut templ.new_instance(self.get_isolate().get_current_context())).to_local_checked();
        // Wrap the raw C++ pointer in an External so it can be referenced
        // from within JavaScript.
        let request_ptr = External::make(self.get_isolate(), request.cast(), HTTP_REQUEST_TAG);
        // Store the request pointer in the JavaScript wrapper.
        result.set_internal_field(0, Local::from_local_external(request_ptr));
        // Return the result through the current handle scope.  Since each
        // of these handles will go away when the handle scope is deleted
        // we need to call Close to let one, the result, escape into the
        // outer handle scope.
        handle_scope.escape(result)
    }

    /// Utility function that extracts the C++ http request object from a
    /// wrapper object.
    pub unsafe fn unwrap_request(obj: Local<Object>) -> Ptr<HttpRequest> {
        let field = obj.get_internal_field(0).as_value().as_external();
        let ptr = field.value(HTTP_REQUEST_TAG);
        ptr.cast()
    }

    /// Callbacks that access the individual fields of request objects.
    pub unsafe fn get_path(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        // Extract the C++ request object from the JavaScript wrapper.
        let request = Self::unwrap_request(info.holder());
        // Fetch the path.
        let path = request.cast::<StringHttpRequest>().path();
        // Wrap the result in a JavaScript string and return it.
        Ptr::to(&mut info.get_return_value()).set_local(
            Ptr::to(&mut String::new_from_utf8(
                info.get_isolate(),
                path.c_str(),
                NewStringType::Normal,
                path.length() as i32,
            ))
            .to_local_checked(),
        );
    }

    pub unsafe fn get_path_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_path(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn get_referrer(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let request = Self::unwrap_request(info.holder());
        let path = request.cast::<StringHttpRequest>().referrer();
        Ptr::to(&mut info.get_return_value()).set_local(
            Ptr::to(&mut String::new_from_utf8(
                info.get_isolate(),
                path.c_str(),
                NewStringType::Normal,
                path.length() as i32,
            ))
            .to_local_checked(),
        );
    }

    pub unsafe fn get_referrer_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_referrer(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn get_host(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let request = Self::unwrap_request(info.holder());
        let path = request.cast::<StringHttpRequest>().host();
        Ptr::to(&mut info.get_return_value()).set_local(
            Ptr::to(&mut String::new_from_utf8(
                info.get_isolate(),
                path.c_str(),
                NewStringType::Normal,
                path.length() as i32,
            ))
            .to_local_checked(),
        );
    }

    pub unsafe fn get_host_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_host(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn get_user_agent(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let request = Self::unwrap_request(info.holder());
        let path = request.cast::<StringHttpRequest>().user_agent();
        Ptr::to(&mut info.get_return_value()).set_local(
            Ptr::to(&mut String::new_from_utf8(
                info.get_isolate(),
                path.c_str(),
                NewStringType::Normal,
                path.length() as i32,
            ))
            .to_local_checked(),
        );
    }

    pub unsafe fn get_user_agent_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::get_user_agent(rt::same_bytes(p0), Ptr::new(p1))
    }

    /// Constructs the template that describes the JavaScript wrapper
    /// type for requests.
    pub unsafe fn make_request_template(isolate: Ptr<Isolate>) -> Local<ObjectTemplate> {
        rt::object!(handle_scope = EscapableHandleScope::construct(isolate));
        let result = ObjectTemplate::make(isolate, Local::new());
        result.set_internal_field_count(1);
        // Add accessors for each of the fields of the request.
        result.set_native_data_property(
            Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                Ptr::new(rt::literal(b"path\0")),
                NewStringType::Internalized,
            )),
            Some(Self::get_path_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        result.set_native_data_property(
            Local::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                Ptr::new(rt::literal(b"referrer\0")),
                NewStringType::Internalized,
            )),
            Some(Self::get_referrer_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        result.set_native_data_property(
            Local::from_local(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                Ptr::new(rt::literal(b"host\0")),
                NewStringType::Internalized,
            )),
            Some(Self::get_host_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        result.set_native_data_property(
            Local::from_local(String::new_from_utf8_literal_with_type::<10, 10>(
                isolate,
                Ptr::new(rt::literal(b"userAgent\0")),
                NewStringType::Internalized,
            )),
            Some(Self::get_user_agent_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        // Again, return the result through the current handle scope.
        handle_scope.escape(result)
    }
}

impl HttpRequestProcessor {
    // --- Test ---

    pub unsafe fn log(event: Ptr<i8>) { rt::printf(c"Logged: %s\n".p(), rt::va!(event)); }
}

/// A simplified http request.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequest {
    pub base: HttpRequest,
    pub path: string,
    pub referrer: string,
    pub host: string,
    pub user_agent: string,
}

rt::derives!(StringHttpRequest, base: HttpRequest);

impl StringHttpRequest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_HTTP_REQUEST_VTABLE));
        self.user_agent.destroy();
        self.host.destroy();
        self.referrer.destroy();
        self.path.destroy();
        HttpRequest::destroy(self);
    }

    #[inline]
    pub unsafe fn path(&self) -> Ptr<string> { self.path.p() }

    #[inline]
    pub unsafe fn referrer(&self) -> Ptr<string> { self.referrer.p() }

    #[inline]
    pub unsafe fn host(&self) -> Ptr<string> { self.host.p() }

    #[inline]
    pub unsafe fn user_agent(&self) -> Ptr<string> { self.user_agent.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringHttpRequestVtable {
    pub destroy: unsafe fn(*mut StringHttpRequest),
    pub delete: unsafe fn(*mut StringHttpRequest),
    pub path: unsafe fn(*mut StringHttpRequest) -> *const string,
    pub referrer: unsafe fn(*mut StringHttpRequest) -> *const string,
    pub host: unsafe fn(*mut StringHttpRequest) -> *const string,
    pub user_agent: unsafe fn(*mut StringHttpRequest) -> *const string,
}

impl rt::Destroy for StringHttpRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringHttpRequest) { StringHttpRequest::destroy(&*this) }
}

pub static STRING_HTTP_REQUEST_VTABLE: rt::Const<(rt::VTable<StringHttpRequestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringHttpRequestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            path: |p0| unsafe {
                let p_ = (*p0).path();
                p_.raw() as *const string
            },
            referrer: |p0| unsafe {
                let p_ = (*p0).referrer();
                p_.raw() as *const string
            },
            host: |p0| unsafe {
                let p_ = (*p0).host();
                p_.raw() as *const string
            },
            user_agent: |p0| unsafe {
                let p_ = (*p0).user_agent();
                p_.raw() as *const string
            },
        },
    },));

impl StringHttpRequest {
    pub unsafe fn construct(
        &self,
        path: Ptr<string>,
        referrer: Ptr<string>,
        host: Ptr<string>,
        user_agent: Ptr<string>,
    ) {
        *self.p().cast::<HttpRequest>().m() = HttpRequest::new();
        self.m().vptr = Ptr::new(rt::table!(STRING_HTTP_REQUEST_VTABLE));
        self.m().path = string::new_copy(path);
        self.m().referrer = string::new_copy(referrer);
        self.m().host = string::new_copy(host);
        self.m().user_agent = string::new_copy(user_agent);
    }
}

pub unsafe fn parse_options(
    argc: i32,
    argv: Ptr<Ptr<i8>>,
    options: Ptr<MapStringBasicStringString>,
    file: Ptr<string>,
) {
    for i in 1..argc {
        rt::scoped!(string, arg = string::with_value(*argv.offset(i as isize), rt::zeroed!(allocator<i8>)));
        let index = arg.find_2(b'=' as i8, 0);
        if index == usize::MAX {
            file.assign_str_str_2(arg.p());
        } else {
            rt::object!(string, mut key = arg.substr(0, index));
            rt::object!(string, mut value = arg.substr(index.wrapping_add(1), usize::MAX));
            options.index_copy_string_basic_string_2(key.p()).assign_str_str_2(value.p());
        }
    }
}

/// Reads a file into a v8 string.
pub unsafe fn read_file(isolate: Ptr<Isolate>, name: Ptr<string>) -> MaybeLocal<String> {
    let file = Ptr::new(fopen(name.c_str().raw(), c"rb".as_ptr()));
    if file.is_null() {
        return MaybeLocal::new();
    }
    fseek(file.raw(), 0, 2);
    let size = ftell(file.raw()) as usize;
    rewind(file.raw());
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        chars = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(rt::array_size::<i8>(size.wrapping_add(1), 0)).cast()
        )
    );
    *chars.get().add(size).m() = 0;
    let mut i: usize = 0;
    while i < size {
        i = i.wrapping_add(fread(chars.get().add(i).raw() as *mut rt::c_void, 1, size.wrapping_sub(i), file.raw()));
        if ferror(file.raw()) != 0 {
            fclose(file.raw());
            return MaybeLocal::new();
        }
    }
    fclose(file.raw());
    let result = String::new_from_utf8(isolate, chars.get(), NewStringType::Normal, size as i32);
    result
}

pub const SAMPLE_SIZE: i32 = 6;

pub static SAMPLE_REQUESTS: rt::Global<[StringHttpRequest; SAMPLE_SIZE as usize]> = rt::Global::zeroed();

pub unsafe fn start_sample_requests() {
    {
        let a = SAMPLE_REQUESTS.p().cast::<StringHttpRequest>();
        rt::scoped!(string, t = string::with_value(c"/process.cc".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"localhost".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_3 = string::with_value(c"google.com".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_4 = string::with_value(c"firefox".p(), rt::zeroed!(allocator<i8>)));
        a.construct(t.p(), t_2.p(), t_3.p(), t_4.p());
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_8, string);
        a.add(1).construct(
            {
                *t_5.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
            {
                *t_6.p().m() = string::with_value(c"localhost".p(), rt::zeroed!(allocator<i8>));
                t_6.live()
            },
            {
                *t_7.p().m() = string::with_value(c"google.net".p(), rt::zeroed!(allocator<i8>));
                t_7.live()
            },
            {
                *t_8.p().m() = string::with_value(c"firefox".p(), rt::zeroed!(allocator<i8>));
                t_8.live()
            },
        );
        rt::temp!(t_9, string);
        rt::temp!(t_10, string);
        rt::temp!(t_11, string);
        rt::temp!(t_12, string);
        a.add(2).construct(
            {
                *t_9.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                t_9.live()
            },
            {
                *t_10.p().m() = string::with_value(c"localhost".p(), rt::zeroed!(allocator<i8>));
                t_10.live()
            },
            {
                *t_11.p().m() = string::with_value(c"google.org".p(), rt::zeroed!(allocator<i8>));
                t_11.live()
            },
            {
                *t_12.p().m() = string::with_value(c"safari".p(), rt::zeroed!(allocator<i8>));
                t_12.live()
            },
        );
        rt::temp!(t_13, string);
        rt::temp!(t_14, string);
        rt::temp!(t_15, string);
        rt::temp!(t_16, string);
        a.add(3).construct(
            {
                *t_13.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                t_13.live()
            },
            {
                *t_14.p().m() = string::with_value(c"localhost".p(), rt::zeroed!(allocator<i8>));
                t_14.live()
            },
            {
                *t_15.p().m() = string::with_value(c"yahoo.com".p(), rt::zeroed!(allocator<i8>));
                t_15.live()
            },
            {
                *t_16.p().m() = string::with_value(c"ie".p(), rt::zeroed!(allocator<i8>));
                t_16.live()
            },
        );
        rt::temp!(t_17, string);
        rt::temp!(t_18, string);
        rt::temp!(t_19, string);
        rt::temp!(t_20, string);
        a.add(4).construct(
            {
                *t_17.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                t_17.live()
            },
            {
                *t_18.p().m() = string::with_value(c"localhost".p(), rt::zeroed!(allocator<i8>));
                t_18.live()
            },
            {
                *t_19.p().m() = string::with_value(c"yahoo.com".p(), rt::zeroed!(allocator<i8>));
                t_19.live()
            },
            {
                *t_20.p().m() = string::with_value(c"safari".p(), rt::zeroed!(allocator<i8>));
                t_20.live()
            },
        );
        rt::temp!(t_21, string);
        rt::temp!(t_22, string);
        rt::temp!(t_23, string);
        rt::temp!(t_24, string);
        a.add(5).construct(
            {
                *t_21.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                t_21.live()
            },
            {
                *t_22.p().m() = string::with_value(c"localhost".p(), rt::zeroed!(allocator<i8>));
                t_22.live()
            },
            {
                *t_23.p().m() = string::with_value(c"yahoo.com".p(), rt::zeroed!(allocator<i8>));
                t_23.live()
            },
            {
                *t_24.p().m() = string::with_value(c"firefox".p(), rt::zeroed!(allocator<i8>));
                t_24.live()
            },
        );
    }
    rt::at_exit!(SAMPLE_REQUESTS.p());
}

pub unsafe fn process_entries(
    isolate: Ptr<Isolate>,
    platform: Ptr<Platform>,
    processor: Ptr<HttpRequestProcessor>,
    count: i32,
    reqs: Ptr<StringHttpRequest>,
) -> bool {
    for i in 0..count {
        let result = processor.cast::<JsHttpRequestProcessor>().process(reqs.offset(i as isize).cast());
        while pump_message_loop(platform, isolate, MessageLoopBehavior::DoNotWait) {}
        if !result {
            return false;
        }
    }
    true
}

pub unsafe fn print_map(m: Ptr<MapStringBasicStringString>) {
    let i = m.begin_mut_3();
    while ne(i, m.end_mut_2()) {
        {
            rt::scoped!(pair<string, string>, entry = pair::<string, string>::from_pair_copy(i.deref()));
            rt::printf(c"%s: %s\n".p(), rt::va!(entry.first.c_str(), entry.second.c_str()));
        }
        i.post_inc(0);
    }
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    if !V8::initialize_icu_default_location(*argv.add(0), Ptr::null()) {
        rt::fprintf(*stderr.p(), c"Failed to initialize ICU\n".p(), rt::va!());
        return 1;
    }
    V8::initialize_external_startup_data(*argv.add(0));
    rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
    V8::initialize_platform(platform.get());
    V8::initialize();
    rt::object!(options = MapStringBasicStringString::construct());
    rt::scoped!(string, file = string::new());
    parse_options(argc, argv, options, file.p());
    if file.empty() {
        rt::fprintf(*stderr.p(), c"No script was specified.\n".p(), rt::va!());
        return 1;
    }
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
    let isolate = Isolate::make(create_params);
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut source = Local::<String>::new();
    if !read_file(isolate, file.p()).to_local(source.p()) {
        rt::fprintf(*stderr.p(), c"Error reading '%s'.\n".p(), rt::va!(file.c_str()));
        return 1;
    }
    rt::scoped!(JsHttpRequestProcessor, processor = JsHttpRequestProcessor::new(isolate, source));
    rt::object!(output = MapStringBasicStringString::construct());
    if !processor.initialize(options, output) {
        rt::fprintf(*stderr.p(), c"Error initializing processor.\n".p(), rt::va!());
        return 1;
    }
    if !process_entries(isolate, platform.get(), processor.p().cast(), SAMPLE_SIZE, SAMPLE_REQUESTS.p().cast()) {
        return 1;
    }
    print_map(output);
    0
}
