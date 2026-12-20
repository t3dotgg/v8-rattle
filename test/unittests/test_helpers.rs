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
use crate::lib::__memory::unique_ptr::unique_ptr_Utf16CharacterStream;
use crate::src::common::globals::{JSParameterCount, allocation_type, kDontAdapt, kRelaxedStore, script_event_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Union_String__Undefined, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{
    SharedFunctionInfo, UncompiledData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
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
) -> Handle<SharedFunctionInfo> {
    let mut scope = HandleScope::new(isolate);
    let _scope = rt::guard(&raw mut scope);
    let resource = CreateSource(maybe_resource);
    let source = DirectHandle::<String_>::internal_new_T_674_f08ef(
        Factory::NewExternalStringFromOneByte(
            Isolate::factory(isolate),
            resource as *mut String__ExternalOneByteStringResource,
        )
        .ToHandleChecked(),
    );
    let script = DirectHandle::<Script>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle_Union_String__Undefined::new_T_669::<String_>(source),
            script_event_type::kCreate,
        ),
    );
    let infos = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            3,
            allocation_type::kYoung,
        ),
    );
    Script::set_infos(
        script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        infos.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    let shared = Factory::NewSharedFunctionInfoForBuiltin(
        Isolate::factory(isolate),
        MaybeDirectHandle::<String_>::new_T_263::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"f".as_ptr(),
                allocation_type::kYoung,
            ),
        ),
        builtin::CompileLazy,
        0,
        kDontAdapt,
        function_kind::kNormalFunction,
    );
    let function_literal_id: i32 = 1;
    SharedFunctionInfo::set_function_literal_id(
        shared.internal_op_arrow_const_e867b().op_arrow(),
        function_literal_id,
        kRelaxedStore,
    );
    SharedFunctionInfo::set_internal_formal_parameter_count(
        shared.internal_op_arrow_const_e867b().op_arrow(),
        ScriptResource::parameter_count(resource) as i32,
    );
    // Ensure that the function can be compiled lazily.
    SharedFunctionInfo::set_uncompiled_data(shared.internal_op_arrow_const_e867b().op_arrow(), internal_Tagged_c3d49::<UncompiledData, Tagged_HeapObject>::internal_new_T_768_2b277::<UncompiledDataWithoutPreparseDataWithJob>(FactoryBase::<Factory>::internal_NewUncompiledDataWithoutPreparseDataWithJob_DirectHandle_String__i32_i32_72d3f(Isolate::factory(isolate) as *mut FactoryBase<Factory>, DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>)), 0, String_::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32).internal_op_deref_const_6bcd5()), UPDATE_WRITE_BARRIER);
    SharedFunctionInfo::SetScript(
        shared.internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
        ReadOnlyRoots::new_Isolate_ptr(isolate),
        script.internal_op_deref_const_6bcd5().base,
        function_literal_id,
        true,
    );
    HandleScope::internal_CloseAndEscape_T_254_d0f9d::<SharedFunctionInfo>(&raw mut scope, shared)
}

pub unsafe fn SourceCharacterStreamForShared(
    isolate: *mut Isolate,
    shared: DirectHandle<SharedFunctionInfo>,
) -> unique_ptr_Utf16CharacterStream {
    // Create a character stream to simulate the parser having done so for the
    // top-level ParseProgram.
    let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
        SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        SourceLocation::CurrentIfDebug(),
    );
    let source = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
            Script::source(script.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut stream = unique_ptr_Utf16CharacterStream::new_165(ScannerStream::For(isolate, source));
    let _stream = rt::guard(&raw mut stream);
    core::mem::forget(_stream);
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
