// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-helpers.cc, test/unittests/test-helpers.h

use crate::builtin_definitions::builtin;
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::{JSParameterCount, allocation_type, kDontAdapt, kRelaxedStore, script_event_type};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Utf16CharacterStream;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Script, DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_Union_String__Undefined,
    DirectHandle_WeakFixedArray, HandleScope, Handle_SharedFunctionInfo, Handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_Script_HeapObject_Tagged, Cast_String__c240};
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_UncompiledData;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;

pub unsafe fn CreateSource(maybe_resource: *mut ScriptResource) -> *mut ScriptResource {
    if maybe_resource.is_null() {
        rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(CreateSource_test_script.p() as *const i8, 12, JSParameterCount(1) as u16),
        )
    } else {
        maybe_resource
    }
}

pub static CreateSource_test_script: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"(x) { x*x; }"));

pub unsafe fn CreateSharedFunctionInfo(
    isolate: *mut Isolate,
    maybe_resource: *mut ScriptResource,
) -> Handle_SharedFunctionInfo {
    let mut scope = HandleScope::new(isolate);
    let _scope = rt::guard(&raw mut scope);
    let resource = CreateSource(maybe_resource);
    let source = DirectHandle_String_::new_String_(
        Factory::NewExternalStringFromOneByte(
            Isolate::factory(isolate),
            resource as *mut String__ExternalOneByteStringResource,
        )
        .ToHandleChecked(),
    );
    let script = DirectHandle_Script::new_Script(FactoryBase_Factory::NewScript(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        DirectHandle_Union_String__Undefined::new_String__DirectHandle_String_(source),
        script_event_type::kCreate,
    ));
    let infos = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        3,
        allocation_type::kYoung,
    ));
    Script::set_infos(script.op_arrow().op_arrow().op_arrow(), infos.op_deref(), UPDATE_WRITE_BARRIER);
    let shared = Factory::NewSharedFunctionInfoForBuiltin(
        Isolate::factory(isolate),
        MaybeDirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"f".as_ptr(),
            allocation_type::kYoung,
        )),
        builtin::CompileLazy,
        0,
        kDontAdapt,
        function_kind::kNormalFunction,
    );
    let function_literal_id: i32 = 1;
    SharedFunctionInfo::set_function_literal_id(shared.op_arrow().op_arrow(), function_literal_id, kRelaxedStore);
    SharedFunctionInfo::set_internal_formal_parameter_count(
        shared.op_arrow().op_arrow(),
        ScriptResource::parameter_count(resource) as i32,
    );
    // Ensure that the function can be compiled lazily.
    SharedFunctionInfo::set_uncompiled_data(
        shared.op_arrow().op_arrow(),
        Tagged_UncompiledData::new_1715(
            FactoryBase_Factory::NewUncompiledDataWithoutPreparseDataWithJob(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                )),
                0,
                String_::length(source.op_arrow().op_arrow().op_arrow()) as i32,
            )
            .op_deref(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    SharedFunctionInfo::SetScript(
        shared.op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
        ReadOnlyRoots::new_Isolate_ptr(isolate),
        script.op_deref().base,
        function_literal_id,
        true,
    );
    HandleScope::CloseAndEscape_SharedFunctionInfo_Handle(&raw mut scope, shared)
}

pub unsafe fn SourceCharacterStreamForShared(
    isolate: *mut Isolate,
    shared: DirectHandle_SharedFunctionInfo,
) -> unique_ptr_Utf16CharacterStream {
    // Create a character stream to simulate the parser having done so for the
    // top-level ParseProgram.
    let script = Cast_Script_HeapObject_Tagged(
        SharedFunctionInfo::script(shared.op_arrow().op_arrow().op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let source = Handle_String_::new_Tagged_String__Isolate_ptr(
        Cast_String__c240(Script::source(script.op_arrow()), SourceLocation::CurrentIfDebug()),
        isolate,
    );
    let mut stream = unique_ptr_Utf16CharacterStream::new_9969(ScannerStream::For(isolate, source));
    let _stream = rt::guard(&raw mut stream);
    _stream.forget();
    stream
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
    pub length_: usize,
    pub parameter_count_: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptResource_vtable {
    pub destroy: unsafe fn(*mut ScriptResource),
    pub delete: unsafe fn(*mut ScriptResource),
    pub IsCacheable: unsafe fn(*const ScriptResource) -> bool,
    pub Unaccount: unsafe fn(*mut ScriptResource, *mut crate::include::v8_isolate::Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const ScriptResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const ScriptResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut ScriptResource),
    pub Lock: unsafe fn(*const ScriptResource),
    pub Unlock: unsafe fn(*const ScriptResource),
    pub data: unsafe fn(*const ScriptResource) -> *const i8,
    pub length: unsafe fn(*const ScriptResource) -> usize,
}

pub static ScriptResource_VTABLE: rt::Const<(rt::VTable<ScriptResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptResource_vtable {
        destroy: ScriptResource::dtor,
        delete: |p0| unsafe {
            ScriptResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: ScriptResource::data,
        length: ScriptResource::length,
    },
},));

impl ScriptResource {
    #[inline]
    pub unsafe fn new(data: *const i8, length: usize, parameter_count: u16) -> Self {
        let mut this = Self {
            base: String__ExternalOneByteStringResource::new(),
            data_: data,
            length_: length,
            parameter_count_: parameter_count,
        };
        this.base.base.vptr = &raw const ScriptResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count_ }
}
