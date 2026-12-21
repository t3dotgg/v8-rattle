// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::macros::{Use, implicit_cast, use_, use_2};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, JSDispatchHandleT, MachineTypeOf, RawPtrT, TNode, Uint64T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    AllocationAlignment, BinaryOperationFeedbackType, CompareOperationFeedbackType,
    DefineKeyedOwnPropertyInLiteralFlag, ForInFeedback, INVALID_DISPATCH_HANDLE_STATIC, IterationKind,
    KeyedAccessStoreMode, LanguageMode, SaveFPRegsMode, StubCallMode, TypeofMode, js_parameter_count,
    print_keyed_access_store_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{CodeAssembler, MessageWithSourceLocation, TypedCodeAssemblerVariable, cast};
use crate::src::compiler::node::Node;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::{ElementsKind, print_elements_kind};
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::ResumeMode;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::js_regexp::{IrRegExpData, RegExpDataType};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::AsyncResumeTaskKind;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, OnNonExistent};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{JSAny, JSAnyNotSmi};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use rt::{Place as _, Ptr, Text as _};

impl CodeAssembler {
    #[inline]
    pub unsafe fn smi_constant_operation(&self, value: Operation) -> TNode<Smi> { self.smi_constant_i32(value as i32) }

    #[inline]
    pub unsafe fn smi_constant_use_counter_feature(&self, value: UseCounterFeature) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_abort_reason(&self, value: AbortReason) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_allocation_alignment(&self, value: AllocationAlignment) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_async_resume_task_kind(&self, value: AsyncResumeTaskKind) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_binary_operation_feedback_type(&self, value: BinaryOperationFeedbackType) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_builtin(&self, value: Builtin) -> TNode<Smi> { self.smi_constant_i32(value) }

    #[inline]
    pub unsafe fn smi_constant_compare_operation_feedback_type(
        &self,
        value: CompareOperationFeedbackType,
    ) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_context_field(&self, value: ContextField) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_define_keyed_own_property_in_literal_flag(
        &self,
        value: DefineKeyedOwnPropertyInLiteralFlag,
    ) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_feedback_slot_kind(&self, value: FeedbackSlotKind) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_for_in_feedback(&self, value: ForInFeedback) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_iteration_kind(&self, value: IterationKind) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_resume_mode(&self, value: ResumeMode) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_access_kind(&self, value: AccessKind) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_language_mode(&self, value: LanguageMode) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_message_template(&self, value: MessageTemplate) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_on_non_existent(&self, value: OnNonExistent) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_regexp_data_type(&self, value: RegExpDataType) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_typeof_mode(&self, value: TypeofMode) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn comment_message_with_source_location(&self, message: MessageWithSourceLocation) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_2!(Use::new(print_str(s.cast(), message.message)));
        if message.loc.to_bool() {
            let a = print_str(s.cast(), c" - ".p());
            rt::object!(string, t = message.loc.to_string());
            print_string(a, t);
        }
        rt::object!(string, t = s.str_move());
        self.emit_comment(t);
    }

    #[inline]
    pub unsafe fn comment_i8(
        &self,
        message: MessageWithSourceLocation,
        args: Ptr<[i8; 18]>,
        args_2: Ptr<[i8; 5]>,
        args_3: Ptr<[i8; 18]>,
    ) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(print_str(s.cast(), message.message)),
                Use::new(print_str(s.cast(), args.cast())),
                Use::new(print_str(s.cast(), args_2.cast())),
                Use::new(print_str(s.cast(), args_3.cast())),
            ];
        }
        if message.loc.to_bool() {
            let a = print_str(s.cast(), c" - ".p());
            rt::object!(string, t = message.loc.to_string());
            print_string(a, t);
        }
        rt::object!(string, t = s.str_move());
        self.emit_comment(t);
    }

    #[inline]
    pub unsafe fn comment_elements_kind(
        &self,
        message: MessageWithSourceLocation,
        args: Ptr<ElementsKind>,
        args_2: Ptr<[i8; 5]>,
        args_3: Ptr<ElementsKind>,
    ) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(print_str(s.cast(), message.message)),
                Use::new(print_elements_kind(s.cast(), *args)),
                Use::new(print_str(s.cast(), args_2.cast())),
                Use::new(print_elements_kind(s.cast(), *args_3)),
            ];
        }
        if message.loc.to_bool() {
            let a = print_str(s.cast(), c" - ".p());
            rt::object!(string, t = message.loc.to_string());
            print_string(a, t);
        }
        rt::object!(string, t = s.str_move());
        self.emit_comment(t);
    }

    #[inline]
    pub unsafe fn comment_keyed_access_store_mode(
        &self,
        message: MessageWithSourceLocation,
        args: Ptr<KeyedAccessStoreMode>,
    ) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_!(Use::new(print_str(s.cast(), message.message)), Use::new(print_keyed_access_store_mode(s.cast(), *args)));
        if message.loc.to_bool() {
            let a = print_str(s.cast(), c" - ".p());
            rt::object!(string, t = message.loc.to_string());
            print_string(a, t);
        }
        rt::object!(string, t = s.str_move());
        self.emit_comment(t);
    }

    #[inline]
    pub unsafe fn load_immutable(&self, base: Ptr<Node>, offset: TNode<WordT>) -> TNode<RawPtrT> {
        self.unchecked_cast::<RawPtrT>(self.load_immutable_machine_type_with_offset(
            MachineTypeOf::<RawPtrT>::VALUE,
            base,
            offset.to_node_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn unaligned_load(&self, base: TNode<RawPtrT>, offset: TNode<IntPtrT>) -> TNode<Uint64T> {
        let mt = MachineTypeOf::<Uint64T>::VALUE;
        self.unchecked_cast::<Uint64T>(self.unaligned_load_machine_type(mt, base, TNode::from_t_node_int_ptr_t(offset)))
    }

    pub unsafe fn atomic_add64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        (*p0).atomic_add64::<IntPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_add64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        (*p0).atomic_add64::<UintPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_sub64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        (*p0).atomic_sub64::<IntPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_sub64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        (*p0).atomic_sub64::<UintPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_and64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        (*p0).atomic_and64::<IntPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_and64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        (*p0).atomic_and64::<UintPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_or64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        (*p0).atomic_or64::<IntPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_or64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        (*p0).atomic_or64::<UintPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_xor64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        (*p0).atomic_xor64::<IntPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_xor64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        (*p0).atomic_xor64::<UintPtrT>(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    /// Calls
    #[inline]
    pub unsafe fn call_runtime_null(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSObject>,
        args_2: TNode<ReadOnly<Null>>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_object(args)),
                implicit_cast(TNode::<Object>::from_t_node_null_read_only(args_2)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_name(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSReceiver>,
        args_2: TNode<Name>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_receiver(args)),
                implicit_cast(TNode::<Object>::from_t_node_name(args_2)),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_5)),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_6)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_10_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
                implicit_cast(args_8),
                implicit_cast(args_9),
                implicit_cast(args_10),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_9_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
                implicit_cast(args_8),
                implicit_cast(args_9),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_8_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
                implicit_cast(args_8),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_7_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_6_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_5_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_object_smi(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_4_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_object_heap_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_5)),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_6)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_with_3_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[implicit_cast(args), implicit_cast(args_2), implicit_cast(args_3)]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_object_boilerplate_description(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<ObjectBoilerplateDescription>,
        args_3: TNode<ClosureFeedbackCellArray>,
        args_4: TNode<Smi>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_object_boilerplate_description(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_closure_feedback_cell_array(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_smi_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Smi>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_7)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_string(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<String>,
        args_3: TNode<Smi>,
        args_4: TNode<String>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_string(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_string(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_tagged_index(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_3)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_js_any_interceptor_info(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<HeapObject>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_interceptor_info(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_5)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_6)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_js_any_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
                implicit_cast(args_4),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_object_function_id_smi(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_smi(args)),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_smi_smi(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_2: TNode<Smi>,
        args_3: TNode<Smi>,
        args_4: TNode<Smi>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_smi(args)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_smi_string(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<String>,
        args_2: TNode<Smi>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Smi>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_string(args)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_7)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime_js_any_tagged_index(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_5)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn tail_call_runtime_2(&self, function: FunctionId, context: TNode<Object>) {
        let argc: i32 = 0;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(function, arity, context, initializer_list::new());
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_map(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSObject>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Map>,
        args_5: TNode<Smi>,
        args_6: TNode<FeedbackVector>,
    ) {
        let argc: i32 = 6;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_object(args)),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_map(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
                implicit_cast(TNode::<Object>::from_t_node_feedback_vector(args_6)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSProxy>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<JSAny>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_proxy(args)),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_4)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_interceptor_info_js_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSObject>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_js_object(args_2)),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_interceptor_info(args_4)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_10_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        let argc: i32 = 10;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
                implicit_cast(args_8),
                implicit_cast(args_9),
                implicit_cast(args_10),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_9_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        let argc: i32 = 9;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
                implicit_cast(args_8),
                implicit_cast(args_9),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_8_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        let argc: i32 = 8;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
                implicit_cast(args_8),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_7_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        let argc: i32 = 7;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
                implicit_cast(args_7),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_6_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let argc: i32 = 6;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
                implicit_cast(args_6),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_5_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
                implicit_cast(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_4_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_3_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast(args), implicit_cast(args_2), implicit_cast(args_3)]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_smi(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Smi>,
    ) {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_3)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_js_any_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Smi>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_2_args(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) {
        let argc: i32 = 2;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast(args), implicit_cast(args_2)]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_feedback_vector(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Smi>,
        args_3: TNode<FeedbackVector>,
        args_4: TNode<Object>,
        args_5: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_feedback_vector(args_3)),
                implicit_cast(args_4),
                implicit_cast(TNode::<Object>::from_t_node_name(args_5)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_3)),
                implicit_cast(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_js_any(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSAny>,
        args_5: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_name(args_5)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_undefined(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<ReadOnly<Undefined>>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_undefined_read_only(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_4)),
                implicit_cast(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_interceptor_info_js_any(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<HeapObject>,
    ) {
        let argc: i32 = 6;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_interceptor_info(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_5)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_6)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
                implicit_cast(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_with_arg(&self, function: FunctionId, context: TNode<Object>, args: TNode<Object>) {
        let argc: i32 = 1;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(function, arity, context, initializer_list::of(&[implicit_cast(args)]));
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_smi(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAnyNotSmi>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<ReadOnly<Undefined>>,
        args_6: TNode<TaggedIndex>,
    ) {
        let argc: i32 = 6;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any_not_smi(args)),
                implicit_cast(args_2),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_undefined_read_only(args_5)),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_6)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_accessor_info(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<HeapObject>,
        args_3: TNode<AccessorInfo>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_accessor_info(args_3)),
                implicit_cast(args_4),
                implicit_cast(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_js_any_js_any(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(args_2),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_3)),
                implicit_cast(args_4),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_heap_object_js_object(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Smi>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSObject>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_smi(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_3)),
                implicit_cast(TNode::<Object>::from_t_node_js_object(args_4)),
                implicit_cast(args_5),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_tagged_index(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(args_3),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_4)),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_5)),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_int32_t(
        &self,
        function: FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<HeapObject>,
    ) {
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(TNode::<Object>::from_t_node_heap_object(args_2)),
            ]),
        );
    }

    ///
    /// If context passed to CallBuiltin is nullptr, it won't be passed to the
    /// builtin.
    #[inline]
    pub unsafe fn call_builtin_with_10_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_10_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_9_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_9_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_8_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_8_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_7_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_7_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_builtin(&self, id: Builtin, context: TNode<Object>) -> TNode<Object> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_call_interface_descriptor(Ptr::to(&mut callable.descriptor()), target, context);
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_void(&self, id: Builtin, context: TNode<Object>) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_stub_call_mode(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_10_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_10_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_9_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_9_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_8_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_8_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_7_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_7_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_6_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_5_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_5_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_4_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_4_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_3_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_3_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_2_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_2_args(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_arg(&self, id: Builtin, context: TNode<Object>, args: TNode<Object>) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.call_stub_r_with_arg(
            StubCallMode::CallCodeObject,
            Ptr::to(&mut callable.descriptor()),
            TNode::from_t_node_code(target),
            context,
            args,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_builtin(&self, id: Builtin, context: TNode<Object>) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_call_interface_descriptor(Ptr::to(&mut callable.descriptor()), target, context);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_10_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_10_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_9_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_9_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_8_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_8_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_7_args(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_7_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    //
    // If context passed to call_stub is nullptr, it won't be passed to the stub.

    #[inline]
    pub unsafe fn call_stub_with_10_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_10_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_9_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_9_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_8_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_8_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_7_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_7_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_call_interface_descriptor(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_stub_call_mode(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_10_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_10_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_9_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_9_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_8_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_8_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_7_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_7_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_6_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_5_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_5_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_4_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_4_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_3_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_3_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
            args_3,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_2_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_2_args(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
            args_2,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_arg(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_with_arg(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
            args,
        ))
    }

    #[inline]
    pub unsafe fn call_builtin_pointer(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Smi>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r_stub_call_mode(
            StubCallMode::CallBuiltinPointer,
            descriptor,
            TNode::from_t_node_smi(target),
            context,
        ))
    }

    #[inline]
    pub unsafe fn tail_call_stub_call_interface_descriptor(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
    ) {
        self.tail_call_stub_impl(descriptor, target, context, initializer_list::new());
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_10_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        self.tail_call_stub_impl(
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
                args_10.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_9_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        self.tail_call_stub_impl(
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_8_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        self.tail_call_stub_impl(
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_7_args(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        self.tail_call_stub_impl(
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_object(
        &self,
        builtin: Builtin,
        context: Ptr<Node>,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<ReadOnly<Undefined>>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_then_bytecode_dispatch_impl(
            Ptr::to(&mut callable.descriptor()),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_word32_t(
        &self,
        builtin: Builtin,
        context: Ptr<Node>,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
    ) {
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_then_bytecode_dispatch_impl(
            Ptr::to(&mut callable.descriptor()),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
        );
    }

    /// A specialized version of CallBuiltin for builtins with JS linkage.
    /// This for example takes care of computing and supplying the argument count.
    #[inline]
    pub unsafe fn call_js_builtin(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: optional_3<TNode<Object>>,
        receiver: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        // DCHECK(Builtins::has_js_linkage(builtin));
        // The receiver is also passed on the stack so needs to be included.
        // DCHECK_EQ(Builtins::get_stack_parameter_count(builtin), 1 + sizeof...(args));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(1);
        let arity = self.int32_constant(argc);
        let dispatch_handle = self.unchecked_cast_t_node::<JSDispatchHandleT, _>(
            self.uint32_constant(*INVALID_DISPATCH_HANDLE_STATIC.p().value()),
        );
        let target = self.heap_constant_no_hole(callable.code());
        cast!(
            self,
            self.call_js_stub_impl(
                Ptr::to(&mut callable.descriptor()),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                new_target,
                arity,
                optional_3::from_value_2(dispatch_handle),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()])
            ),
            Object
        )
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn call_js(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        // DCHECK(Builtins::IsAnyCall(builtin));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(0);
        let arity = self.int32_constant(argc);
        let target = self.heap_constant_no_hole(callable.code());
        cast!(
            self,
            self.call_js_stub_impl(
                Ptr::to(&mut callable.descriptor()),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional_3::from_nullopt_t(NULLOPT),
                arity,
                optional_3::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr()])
            ),
            JSAny
        )
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    /// Construct the given JavaScript callable through a JS Construct builtin.
    #[inline]
    pub unsafe fn construct_js(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        // DCHECK_EQ(builtin, Builtin::Construct);
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(0);
        let arity = self.int32_constant(argc);
        let receiver =
            Ptr::to(&mut self.cast_t_node(self.load_root(RootIndex::UndefinedValue), Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<JSAny>();
        let target = self.heap_constant_no_hole(callable.code());
        cast!(
            self,
            self.call_js_stub_impl(
                Ptr::to(&mut callable.descriptor()),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional_3::from_value_3::<_, JSAny>(new_target),
                arity,
                optional_3::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr()])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn construct_js_with_3_args(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        // DCHECK_EQ(builtin, Builtin::Construct);
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(3);
        let arity = self.int32_constant(argc);
        let receiver =
            Ptr::to(&mut self.cast_t_node(self.load_root(RootIndex::UndefinedValue), Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<JSAny>();
        let target = self.heap_constant_no_hole(callable.code());
        cast!(
            self,
            self.call_js_stub_impl(
                Ptr::to(&mut callable.descriptor()),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional_3::from_value_3::<_, JSAny>(new_target),
                arity,
                optional_3::from_nullopt_t(NULLOPT),
                initializer_list::of(&[
                    receiver.to_node_ptr(),
                    args.to_node_ptr(),
                    args_2.to_node_ptr(),
                    args_3.to_node_ptr()
                ])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn construct_js_with_2_args(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        // DCHECK_EQ(builtin, Builtin::Construct);
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(2);
        let arity = self.int32_constant(argc);
        let receiver =
            Ptr::to(&mut self.cast_t_node(self.load_root(RootIndex::UndefinedValue), Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<JSAny>();
        let target = self.heap_constant_no_hole(callable.code());
        cast!(
            self,
            self.call_js_stub_impl(
                Ptr::to(&mut callable.descriptor()),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional_3::from_value_3::<_, JSAny>(new_target),
                arity,
                optional_3::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr(), args_2.to_node_ptr()])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn construct_js_with_arg(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
        args: TNode<Object>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        // DCHECK_EQ(builtin, Builtin::Construct);
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(1);
        let arity = self.int32_constant(argc);
        let receiver =
            Ptr::to(&mut self.cast_t_node(self.load_root(RootIndex::UndefinedValue), Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<JSAny>();
        let target = self.heap_constant_no_hole(callable.code());
        cast!(
            self,
            self.call_js_stub_impl(
                Ptr::to(&mut callable.descriptor()),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional_3::from_value_3::<_, JSAny>(new_target),
                arity,
                optional_3::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()])
            ),
            JSAny
        )
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function(&self, function: Ptr<Node>, return_type: optional_3<MachineType>) -> Ptr<Node> {
        self.call_c_function_with_args(function, return_type, initializer_list::new())
    }

    /// Call to a C function without a function discriptor on AIX.
    #[inline]
    pub unsafe fn call_c_function_without_function_descriptor_machine_type(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        cargs: pair<MachineType, TNode<String>>,
        cargs_2: pair<MachineType, TNode<Int32T>>,
        cargs_3: pair<MachineType, TNode<RawPtrT>>,
        cargs_4: pair<MachineType, TNode<RawPtrT>>,
        cargs_5: pair<MachineType, TNode<RawPtrT>>,
        cargs_6: pair<MachineType, TNode<Int32T>>,
        cargs_7: pair<MachineType, TNode<Int32T>>,
        cargs_8: pair<MachineType, TNode<ExternalReference>>,
        cargs_9: pair<MachineType, TNode<IrRegExpData>>,
    ) -> Ptr<Node> {
        self.call_c_function_without_function_descriptor(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_4),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_5),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_6),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_7),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_8),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_9),
            ]),
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn call_c_function_with_caller_saved_registers_machine_type_node(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair<MachineType, TNode<IntPtrT>>,
        cargs_2: pair<MachineType, TNode<IntPtrT>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_caller_saved_registers(
            function,
            return_type,
            mode,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_stub_call_mode(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(call_mode, descriptor, target, context, initializer_list::new())
    }

    #[inline]
    pub unsafe fn call_stub_r_with_10_args(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
                args_10.to_node_ptr(),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_9_args(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
                args_9.to_node_ptr(),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_8_args(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
                args_8.to_node_ptr(),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_7_args(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[
                args.to_node_ptr(),
                args_2.to_node_ptr(),
                args_3.to_node_ptr(),
                args_4.to_node_ptr(),
                args_5.to_node_ptr(),
                args_6.to_node_ptr(),
                args_7.to_node_ptr(),
            ]),
        )
    }
}

impl TypedCodeAssemblerVariable<Object> {
    #[inline]
    pub unsafe fn assign_object(&self, variable: Ptr<Self>) { self.bind(variable.value().to_node_ptr()); }
}
