// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-helpers.cc, test/unittests/test-helpers.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::common::globals::{AllocationType, DONT_ADAPT, RELAXED_STORE, ScriptEventType, js_parameter_count};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
    pub length: usize,
    pub parameter_count: u16,
}

rt::derives!(ScriptResource, base: ExternalOneByteStringResource);

impl ScriptResource {
    #[inline]
    pub unsafe fn new(data: Ptr<i8>, length: usize, parameter_count: u16) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length, parameter_count };
        this.vptr = Ptr::new(rt::table!(SCRIPT_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn parameter_count(&self) -> u16 { self.parameter_count }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptResourceVtable {
    pub destroy: unsafe fn(*mut ScriptResource),
    pub delete: unsafe fn(*mut ScriptResource),
    pub is_cacheable: unsafe fn(*const ScriptResource) -> bool,
    pub unaccount: unsafe fn(*mut ScriptResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const ScriptResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const ScriptResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut ScriptResource),
    pub lock: unsafe fn(*const ScriptResource),
    pub unlock: unsafe fn(*const ScriptResource),
    pub data: unsafe fn(*const ScriptResource) -> *const i8,
    pub length: unsafe fn(*const ScriptResource) -> usize,
}

pub static SCRIPT_RESOURCE_VTABLE: rt::Const<(rt::VTable<ScriptResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const i8 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

pub unsafe fn create_source(maybe_resource: Ptr<ScriptResource>) -> Ptr<ScriptResource> {
    if maybe_resource.is_null() {
        rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(TEST_SCRIPT.p().cast(), 12, js_parameter_count(1) as u16),
        )
    } else {
        maybe_resource
    }
}

pub static TEST_SCRIPT: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"(x) { x*x; }"));

pub unsafe fn create_shared_function_info(
    isolate: Ptr<isolate::Isolate>,
    maybe_resource: Ptr<ScriptResource>,
) -> Handle_2<SharedFunctionInfo> {
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    let resource = create_source(maybe_resource);
    let source = <DirectHandle<String>>::from_handle(
        isolate.factory().new_external_string_from_one_byte(resource.cast()).to_handle_checked(),
    );
    let script = <DirectHandle<Script>>::from_handle(
        isolate.factory().new_script(DirectHandleString::from_direct_handle(source), ScriptEventType::Create),
    );
    let infos =
        <DirectHandle<WeakFixedArray>>::from_handle(isolate.factory().new_weak_fixed_array(3, AllocationType::Young));
    script.set_infos(infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    let shared = isolate.factory().new_shared_function_info_for_builtin(
        MaybeDirectHandle::from_handle::<String, _>(
            isolate.factory().new_string_from_ascii_checked(c"f".p(), AllocationType::Young),
        ),
        builtin::CompileLazy,
        0,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    );
    let function_literal_id: i32 = 1;
    shared.set_function_literal_id(function_literal_id, RELAXED_STORE);
    shared.set_internal_formal_parameter_count(resource.parameter_count() as i32);
    // Ensure that the function can be compiled lazily.
    shared.set_uncompiled_data(
        Tagged::from_tagged(
            isolate
                .factory()
                .new_uncompiled_data_without_preparse_data_with_job::<isolate::Isolate>(
                    DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
                    0,
                    source.length() as i32,
                )
                .deref(),
        ),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    shared.set_script_isolate_for_sandbox(
        IsolateForSandbox::from_isolate(isolate),
        ReadOnlyRoots::from_isolate(isolate),
        script.deref().base,
        function_literal_id,
        true,
    );
    scope.close_and_escape(shared)
}

pub unsafe fn source_character_stream_for_shared(
    isolate: Ptr<isolate::Isolate>,
    shared: DirectHandle<SharedFunctionInfo>,
) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
    // Create a character stream to simulate the parser having done so for the
    // top-level parse_program.
    let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared.script());
    let source =
        Handle_2::with_object(cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()), isolate);
    let mut stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(
        ScannerStream::for_(isolate, source),
    );
    let _stream = rt::guard(stream.p());
    core::mem::forget(_stream);
    stream
}
