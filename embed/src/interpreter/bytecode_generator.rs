// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-generator.cc, src/interpreter/bytecode-generator.h
// What libv8.so has in another form than src/interpreter/bytecode_generator.rs, or alone.

use super::*;
use crate::include::v8_extension::ExtensionVtable;
use crate::include::v8_local_handle::Local;
use crate::include::v8_template::FunctionTemplate;

impl BytecodeGenerator {
    pub unsafe fn allocate_deferred_constants_isolate(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) {
        if self.top_level_builder().has_top_level_declaration() {
            // Build global declaration pair array.
            let declarations =
                self.top_level_builder().allocate_declarations_isolate(self.info(), self.p(), script, isolate);
            if declarations.base.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                self.top_level_builder().constant_pool_entry(),
                Handle::from_handle(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(self.function_literals.begin_mut(), self.function_literals.end_mut()) {
            let expr = literal.first;
            let shared_info =
                Compiler::get_shared_function_info_isolate(expr, DirectHandle::from_handle(script), isolate);
            if shared_info.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                literal.second,
                Handle::from_handle(indirect_handle_with_isolate(shared_info, isolate)),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(self.native_function_literals.begin_mut(), self.native_function_literals.end_mut()) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
            // Compute the function template for the native function.
            let object = expr.extension();
            let info: Local<FunctionTemplate> = rt::same_bytes(((*object.cast::<Ptr<ExtensionVtable>>())
                .get_native_function_template)(
                object.raw(),
                v8_isolate.raw(),
                rt::same_bytes(Utils::to_local_internalized_string(expr.name())),
            ));
            let shared_info = FunctionTemplateInfo::get_or_create_shared_function_info_isolate(
                isolate,
                Utils::open_direct_handle_function_template(info.deref()),
                MaybeDirectHandle::<Name>::from_direct_handle_internalized_string(expr.name()),
            );
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(shared_info));
        }
        for call in rt::values(self.eval_calls.begin_mut(), self.eval_calls.end_mut()) {
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = call.first.eval_scope_info_index() as i32;
            if script
                .infos()
                .get_with_acquire_load_tag(index as u32, ACQUIRE_LOAD)
                .get_heap_object_if_weak_weak(current.p().cast())
            {
                check_eq_5!(current, call.second.scope_info().deref(), c"current == *call.second->scope_info()");
            } else {
                script.infos().set_value_release_store_tag(
                    call.first.eval_scope_info_index(),
                    TaggedUnion::from_tagged_weak(make_weak(call.second.scope_info().deref())),
                    RELEASE_STORE,
                    DEFAULT_MODE,
                );
            }
        }
        // Build object literal constant properties
        for literal in rt::values(self.object_literals.begin_mut(), self.object_literals.end_mut()) {
            let object_literal_builder = literal.first;
            if object_literal_builder.properties_count() > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = object_literal_builder.get_or_build_boilerplate_description(isolate);
                self.builder()
                    .set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
            }
        }
        // Build array literal constant elements
        for literal in rt::values(self.array_literals.begin_mut(), self.array_literals.end_mut()) {
            let array_literal_builder = literal.first;
            let constant_elements = array_literal_builder.get_or_build_boilerplate_description(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_elements));
        }
        // Build class literal boilerplates.
        for literal in rt::values(self.class_literals.begin_mut(), self.class_literals.end_mut()) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::make_isolate(isolate, class_literal, AllocationType::Old);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(class_boilerplate));
        }
        // Build template literals.
        for literal in rt::values(self.template_objects.begin_mut(), self.template_objects.end_mut()) {
            let get_template_object = literal.first;
            let description = get_template_object.get_or_build_description_isolate(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(description));
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(self.proto_assign_seq.begin_mut(), self.proto_assign_seq.end_mut()) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = literal.first.get_or_build_boilerplate_description(isolate, script);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
        }
    }

    pub unsafe fn allocate_deferred_constants_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        script: Handle_2<Script>,
    ) {
        if self.top_level_builder().has_top_level_declaration() {
            // Build global declaration pair array.
            let declarations =
                self.top_level_builder().allocate_declarations_local_isolate(self.info(), self.p(), script, isolate);
            if declarations.base.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                self.top_level_builder().constant_pool_entry(),
                Handle::from_handle(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(self.function_literals.begin_mut(), self.function_literals.end_mut()) {
            let expr = literal.first;
            let shared_info =
                Compiler::get_shared_function_info_local_isolate(expr, DirectHandle::from_handle(script), isolate);
            if shared_info.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                literal.second,
                Handle::from_handle(indirect_handle_with_isolate_local_isolate(shared_info, isolate)),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(self.native_function_literals.begin_mut(), self.native_function_literals.end_mut()) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
            // Compute the function template for the native function.
            let object = expr.extension();
            let info: Local<FunctionTemplate> = rt::same_bytes(((*object.cast::<Ptr<ExtensionVtable>>())
                .get_native_function_template)(
                object.raw(),
                v8_isolate.raw(),
                rt::same_bytes(Utils::to_local_internalized_string(expr.name())),
            ));
            let shared_info = FunctionTemplateInfo::get_or_create_shared_function_info(
                isolate,
                Utils::open_direct_handle_function_template(info.deref()),
                DirectHandle::from_direct_handle_internalized_string(expr.name()),
            );
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(shared_info));
        }
        for call in rt::values(self.eval_calls.begin_mut(), self.eval_calls.end_mut()) {
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = call.first.eval_scope_info_index() as i32;
            if script
                .infos()
                .get_with_acquire_load_tag(index as u32, ACQUIRE_LOAD)
                .get_heap_object_if_weak_weak(current.p().cast())
            {
                check_eq_5!(current, call.second.scope_info().deref(), c"current == *call.second->scope_info()");
            } else {
                script.infos().set_value_release_store_tag(
                    call.first.eval_scope_info_index(),
                    TaggedUnion::from_tagged_weak(make_weak(call.second.scope_info().deref())),
                    RELEASE_STORE,
                    DEFAULT_MODE,
                );
            }
        }
        // Build object literal constant properties
        for literal in rt::values(self.object_literals.begin_mut(), self.object_literals.end_mut()) {
            let object_literal_builder = literal.first;
            if object_literal_builder.properties_count() > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = object_literal_builder.get_or_build_boilerplate_description(isolate);
                self.builder()
                    .set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
            }
        }
        // Build array literal constant elements
        for literal in rt::values(self.array_literals.begin_mut(), self.array_literals.end_mut()) {
            let array_literal_builder = literal.first;
            let constant_elements = array_literal_builder.get_or_build_boilerplate_description(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_elements));
        }
        // Build class literal boilerplates.
        for literal in rt::values(self.class_literals.begin_mut(), self.class_literals.end_mut()) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::make_local_isolate(isolate, class_literal, AllocationType::Old);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(class_boilerplate));
        }
        // Build template literals.
        for literal in rt::values(self.template_objects.begin_mut(), self.template_objects.end_mut()) {
            let get_template_object = literal.first;
            let description = get_template_object.get_or_build_description_local_isolate(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(description));
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(self.proto_assign_seq.begin_mut(), self.proto_assign_seq.end_mut()) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = literal.first.get_or_build_boilerplate_description(isolate, script);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
        }
    }
}
