// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-helpers.cc, test/unittests/test-helpers.h

use crate::builtin_definitions::builtin;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::common::globals::{AllocationType, DONT_ADAPT, RELAXED_STORE, ScriptEventType, js_parameter_count};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    SharedFunctionInfo, UncompiledData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
    pub length: usize,
    pub parameter_count: u16,
}

impl ScriptResource {
    #[inline]
    pub unsafe fn new(data: *const i8, length: usize, parameter_count: u16) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length, parameter_count };
        this.base.base.vptr = rt::table!(SCRIPT_RESOURCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count }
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
    type_info: std::ptr::null(),
    slots: ScriptResourceVtable {
        destroy: ScriptResource::destroy,
        delete: |p0| unsafe {
            ScriptResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: ScriptResource::data,
        length: ScriptResource::length,
    },
},));

pub unsafe fn create_source(maybe_resource: *mut ScriptResource) -> *mut ScriptResource {
    if maybe_resource.is_null() {
        rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(TEST_SCRIPT.p() as *const i8, 12, js_parameter_count(1) as u16),
        )
    } else {
        maybe_resource
    }
}

pub static TEST_SCRIPT: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"(x) { x*x; }"));

pub unsafe fn create_shared_function_info(
    isolate: *mut isolate::Isolate,
    maybe_resource: *mut ScriptResource,
) -> Handle<SharedFunctionInfo> {
    rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
    let resource = create_source(maybe_resource);
    let source = DirectHandle::<String>::from_handle(
        Factory::new_external_string_from_one_byte(
            isolate::Isolate::factory(isolate),
            resource as *mut ExternalOneByteStringResource,
        )
        .to_handle_checked(),
    );
    let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
        isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        DirectHandle::<Union<String, Undefined>>::from_direct_handle(source),
        ScriptEventType::Create,
    ));
    let infos = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<Factory>::new_weak_fixed_array(
        isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        3,
        AllocationType::Young,
    ));
    Script::set_infos(script.arrow().arrow().arrow(), infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    let shared = Factory::new_shared_function_info_for_builtin(
        isolate::Isolate::factory(isolate),
        MaybeDirectHandle::<String>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"f".as_ptr(),
            AllocationType::Young,
        )),
        builtin::CompileLazy,
        0,
        DONT_ADAPT,
        FunctionKind::NormalFunction,
    );
    let function_literal_id: i32 = 1;
    SharedFunctionInfo::set_function_literal_id(shared.arrow().arrow(), function_literal_id, RELAXED_STORE);
    SharedFunctionInfo::set_internal_formal_parameter_count(
        shared.arrow().arrow(),
        ScriptResource::parameter_count(resource) as i32,
    );
    // Ensure that the function can be compiled lazily.
    SharedFunctionInfo::set_uncompiled_data(
        shared.arrow().arrow(),
        <Tagged<UncompiledData>>::from_tagged::<UncompiledDataWithoutPreparseDataWithJob>(
            FactoryBase::<Factory>::new_uncompiled_data_without_preparse_data_with_job::<isolate::Isolate>(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                    isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                0,
                String::length(source.arrow().arrow().arrow()) as i32,
            )
            .deref(),
        ),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    SharedFunctionInfo::set_script_isolate_for_sandbox(
        shared.arrow().arrow(),
        IsolateForSandbox::new::<isolate::Isolate>(isolate),
        ReadOnlyRoots::from_isolate(isolate),
        script.deref().base,
        function_literal_id,
        true,
    );
    HandleScope::close_and_escape::<SharedFunctionInfo>(&raw mut scope, shared)
}

pub unsafe fn source_character_stream_for_shared(
    isolate: *mut isolate::Isolate,
    shared: DirectHandle<SharedFunctionInfo>,
) -> unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>> {
    // Create a character stream to simulate the parser having done so for the
    // top-level parse_program.
    let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
        shared.arrow().arrow().arrow(),
    ));
    let source = Handle::<String>::with_object(
        cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
            Script::source(script.arrow()),
        ),
        isolate,
    );
    let mut stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(
        ScannerStream::for_(isolate, source),
    );
    let _stream = rt::guard(&raw mut stream);
    core::mem::forget(_stream);
    stream
}
