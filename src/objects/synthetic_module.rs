// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/synthetic-module-inl.h, src/objects/synthetic-module.cc, src/objects/synthetic-module.h

use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local_Context, Local_Value, MaybeLocal_Promise};
use crate::include::v8_maybe::{Just_bool_148, Maybe_bool, Nothing_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::message_template::message_template;
use crate::src::copies::common::globals::FUNCTION_CAST_fn;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_4823, DirectHandle_Cell, DirectHandle_FixedArray, DirectHandle_InState_SyntheticModule_1,
    DirectHandle_InState_SyntheticModule_3, DirectHandle_JSObject, DirectHandle_Module, DirectHandle_Object,
    DirectHandle_ObjectHashTable, DirectHandle_String_, DirectHandle_SyntheticModule, Handle_InState_SyntheticModule_1,
    Handle_Module, Handle_Object, Handle_ObjectHashTable, direct_handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSPromise, MaybeHandle_Cell, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::{
    Cast_Cell_Object_Handle, Cast_Cell_Object_Tagged, Cast_JSPromise_Object_DirectHandle, Cast_String__Object_Tagged,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_table::ObjectHashTableBase_ObjectHashTable_cadf;
use crate::src::objects::heap_object::{IsCell, IsJSPromise};
use crate::src::objects::module::{Module, Module_InState_SyntheticModule_1};
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined_Tagged_HeapObject};
use crate::src::objects::tagged::{
    Tagged_FixedArray, Tagged_Foreign, Tagged_Object, Tagged_String_, Tagged_Union_JSPromise_Undefined,
};
use crate::src::objects::tagged_field::{
    TaggedMember_FixedArray, TaggedMember_Foreign, TaggedMember_Object, TaggedMember_String_,
};

impl SyntheticModule {
    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged_String_ { (*this).name_.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).name_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn export_names(this: *const Self) -> Tagged_FixedArray { (*this).export_names_.load() }

    #[inline]
    pub unsafe fn set_export_names(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).export_names_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn evaluation_steps(this: *const Self) -> Tagged_Foreign { (*this).evaluation_steps_.load() }

    #[inline]
    pub unsafe fn set_evaluation_steps(this: *mut Self, value: Tagged_Foreign, mode: WriteBarrierMode) {
        TaggedMember_Foreign::store(&raw mut (*this).evaluation_steps_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn host_defined_options(this: *const Self) -> Tagged_Object { (*this).host_defined_options_.load() }

    #[inline]
    pub unsafe fn set_host_defined_options(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).host_defined_options_, &raw mut (*this).base.base, value, mode);
    }

    // Implements SetSyntheticModuleBinding:
    // https://heycam.github.io/webidl/#setsyntheticmoduleexport
    pub unsafe fn SetExport(
        isolate: *mut Isolate,
        module: DirectHandle_SyntheticModule,
        export_name: DirectHandle_String_,
        export_value: DirectHandle_Object,
    ) -> Maybe_bool {
        let exports = DirectHandle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(module.op_arrow().op_arrow().op_arrow() as *const Module),
            isolate,
        );
        let export_object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                exports.op_arrow().op_arrow().op_arrow() as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String__DirectHandle_String_(export_name),
            ),
            isolate,
        );
        if !IsCell(export_object.op_deref()) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_DirectHandle_String_(
                        Isolate::factory(isolate),
                        message_template::kModuleExportUndefined,
                        export_name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Nothing_bool();
        }
        // Spec step 2: Set the mutable binding of export_name to export_value
        Cell::set_value(
            Cast_Cell_Object_Tagged(export_object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            export_value.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Just_bool_148(true)
    }

    pub unsafe fn SetExportStrict(
        isolate: *mut Isolate,
        module: DirectHandle_SyntheticModule,
        export_name: DirectHandle_String_,
        export_value: DirectHandle_Object,
    ) {
        let exports = DirectHandle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(module.op_arrow().op_arrow().op_arrow() as *const Module),
            isolate,
        );
        let export_object = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                exports.op_arrow().op_arrow().op_arrow() as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String__DirectHandle_String_(export_name),
            ),
            isolate,
        );
        rt::check!(IsCell(export_object.op_deref()), V8_Fatal, c"IsCell(*export_object)");
        let set_export_result = Self::SetExport(isolate, module, export_name, export_value);
        rt::check!(Maybe_bool::FromJust_const(&raw const set_export_result), V8_Fatal, c"set_export_result.FromJust()");
    }

    // Implements Synthetic Module Record's ResolveExport concrete method:
    // https://heycam.github.io/webidl/#smr-resolveexport
    pub unsafe fn ResolveExport(
        isolate: *mut Isolate,
        module: DirectHandle_4823,
        module_specifier: DirectHandle_String_,
        export_name: DirectHandle_String_,
        mut loc: MessageLocation,
        must_resolve: bool,
    ) -> MaybeHandle_Cell {
        let object = Handle_Object::new_Tagged_Object_Isolate_ptr(
            ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                Module::exports(&raw const (*module.op_arrow().op_arrow().op_arrow()).base.base).op_arrow()
                    as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                DirectHandle_Object::new_String__DirectHandle_String_(export_name),
            ),
            isolate,
        );
        if IsCell(object.op_deref()) {
            return MaybeHandle_Cell::new_Cell(Cast_Cell_Object_Handle(object, SourceLocation::CurrentIfDebug()));
        }
        if !must_resolve {
            return MaybeHandle_Cell::new_NullMaybeHandleType(kNullMaybeHandle);
        }
        Isolate::ThrowAt(
            isolate,
            DirectHandle_JSObject::new_JSObject(Factory::NewSyntaxError_d5f4(
                Isolate::factory(isolate),
                message_template::kUnresolvableExport,
                module_specifier,
                export_name,
            )),
            &raw mut loc,
        );
        MaybeHandle_Cell::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    // Implements Synthetic Module Record's Instantiate concrete method :
    // https://heycam.github.io/webidl/#smr-instantiate
    pub unsafe fn PrepareInstantiate(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SyntheticModule_1,
        context: Local_Context,
    ) -> bool {
        let mut exports = Handle_ObjectHashTable::new_Tagged_ObjectHashTable(
            Module::exports(&raw const (*module.op_arrow().op_arrow().op_arrow()).base.base),
            isolate,
        );
        let export_names = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::export_names(module.op_arrow().op_arrow().op_arrow() as *const Self),
            isolate,
        );
        // Spec step 7: For each export_name in module->export_names...
        let export_names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*export_names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..export_names_len {
            // Spec step 7.1: Create a new mutable binding for export_name.
            // Spec step 7.2: Initialize the new mutable binding to undefined.
            let cell = DirectHandle_Cell::new_Cell(Factory::NewCell(Isolate::factory(isolate)));
            let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        export_names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            rt::check!(
                IsTheHole(ObjectHashTableBase_ObjectHashTable_cadf::Lookup(
                    exports.op_arrow().op_arrow() as *mut ObjectHashTableBase_ObjectHashTable_cadf,
                    DirectHandle_Object::new_String__DirectHandle_String_(name)
                )),
                V8_Fatal,
                c"IsTheHole(exports->Lookup(name))"
            );
            exports = ObjectHashTableBase_ObjectHashTable_cadf::Put(
                isolate,
                exports,
                DirectHandle_Object::new_String__DirectHandle_String_(name),
                DirectHandle_Object::new_Cell_DirectHandle_Cell(cell),
            );
        }
        Module_InState_SyntheticModule_1::set_exports(
            module.op_arrow().op_arrow().op_arrow(),
            exports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        true
    }

    // Second step of module instantiation.  No real work to do for SyntheticModule
    // as there are no imports or indirect exports to resolve;
    // just update status.
    pub unsafe fn FinishInstantiate(isolate: *mut Isolate, module: Handle_InState_SyntheticModule_1) -> bool {
        let linked = Module::TransitionStatus_3_Handle_SyntheticModule_1(module);
        // Ensure that if the namespace binding was created it is not empty.
        if !IsUndefined_Tagged_HeapObject(
            Module::module_namespace(&raw const (*linked.op_arrow().op_arrow()).base.base).base,
        ) {
            Module::GetModuleNamespace(
                isolate,
                Handle_Module::new_InState_SyntheticModule_3(linked),
                module_import_phase::kEvaluation,
            );
        }
        true
    }

    pub unsafe fn Evaluate(
        isolate: *mut Isolate,
        module: DirectHandle_InState_SyntheticModule_3,
    ) -> MaybeDirectHandle_JSPromise {
        // Module::Evaluate returns the top-level capability of an already evaluated
        // or errored synthetic module.
        let evaluating = Module::TransitionStatus_4_DirectHandle_SyntheticModule_3(module);
        let evaluation_steps = FUNCTION_CAST_fn(Foreign::foreign_address_82(
            Self::evaluation_steps(evaluating.op_arrow().op_arrow().op_arrow() as *const Self).op_arrow(),
        ));
        // Deliberately received as a v8::Local<v8::Value>: the deprecated callback
        // signature only promises a Promise, it doesn't guarantee one.
        let mut result = Local_Value::new();
        if !MaybeLocal_Promise::ToLocal_Value(
            &rt::known(evaluation_steps)(
                rt::same_bytes(Utils::ToLocal_Handle_NativeContext(Isolate::native_context(isolate))),
                rt::same_bytes(Utils::ToLocal_DirectHandle_Module(DirectHandle_Module::new_InState_SyntheticModule_4(
                    evaluating,
                ))),
            ),
            &raw mut result,
        ) {
            Module::RecordError_DirectHandle_SyntheticModule_4(
                isolate,
                evaluating,
                direct_handle_Object(Isolate::exception(isolate), isolate),
            );
            return MaybeDirectHandle_JSPromise::new();
        }
        let result_from_callback =
            Utils::OpenDirectHandle_Data_ptr(Local_Value::op_deref(&raw const result) as *const Data, false);
        rt::check!(IsJSPromise(result_from_callback.op_deref()), V8_Fatal, c"IsJSPromise(*result_from_callback)");
        let capability = Cast_JSPromise_Object_DirectHandle(result_from_callback, SourceLocation::CurrentIfDebug());
        let evaluated = Module::TransitionStatus_6_DirectHandle_SyntheticModule_4(evaluating);
        Module::set_top_level_capability(
            &raw mut (*evaluated.op_arrow().op_arrow().op_arrow()).base.base,
            Tagged_Union_JSPromise_Undefined::new_JSPromise(capability.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle_JSPromise::new_JSPromise(capability)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SyntheticModule {
    pub base: Module,
    pub name_: TaggedMember_String_,
    pub export_names_: TaggedMember_FixedArray,
    pub evaluation_steps_: TaggedMember_Foreign,
    pub host_defined_options_: TaggedMember_Object,
}
