// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::macros::{Use, implicit_cast, use_};
use crate::src::base::strong_alias::JSDispatchHandle;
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
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerVariable, MessageWithSourceLocation,
    TypedCodeAssemblerVariable, cast_3,
};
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
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExpFlag, RegExpDataType};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::microtask::AsyncResumeTaskKind;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, OnNonExistent};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;

impl CodeAssembler {
    #[inline]
    pub unsafe fn smi_constant_operation(this: *mut Self, value: Operation) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_use_counter_feature(this: *mut Self, value: UseCounterFeature) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_abort_reason(this: *mut Self, value: AbortReason) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_allocation_alignment(this: *mut Self, value: AllocationAlignment) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_async_resume_task_kind(this: *mut Self, value: AsyncResumeTaskKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_binary_operation_feedback_type(
        this: *mut Self,
        value: BinaryOperationFeedbackType,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_builtin(this: *mut Self, value: Builtin) -> TNode<Smi> {
        Self::smi_constant_i32(this, value)
    }

    #[inline]
    pub unsafe fn smi_constant_compare_operation_feedback_type(
        this: *mut Self,
        value: CompareOperationFeedbackType,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_context_field(this: *mut Self, value: ContextField) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_define_keyed_own_property_in_literal_flag(
        this: *mut Self,
        value: DefineKeyedOwnPropertyInLiteralFlag,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_feedback_slot_kind(this: *mut Self, value: FeedbackSlotKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_for_in_feedback(this: *mut Self, value: ForInFeedback) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_iteration_kind(this: *mut Self, value: IterationKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_resume_mode(this: *mut Self, value: ResumeMode) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_access_kind(this: *mut Self, value: AccessKind) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_js_regexp_flag(this: *mut Self, value: JSRegExpFlag) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_language_mode(this: *mut Self, value: LanguageMode) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_message_template(this: *mut Self, value: MessageTemplate) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_on_non_existent(this: *mut Self, value: OnNonExistent) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_regexp_data_type(this: *mut Self, value: RegExpDataType) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn smi_constant_typeof_mode(this: *mut Self, value: TypeofMode) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn comment_message_with_source_location(this: *mut Self, message: MessageWithSourceLocation) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_!(Use::new(print_str(s as *mut ostream, message.message)));
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_i8(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *const [i8; 18],
        args_2: *const [i8; 5],
        args_3: *const [i8; 18],
    ) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(print_str(s as *mut ostream, message.message)),
                Use::new(print_str(s as *mut ostream, args as *const i8)),
                Use::new(print_str(s as *mut ostream, args_2 as *const i8)),
                Use::new(print_str(s as *mut ostream, args_3 as *const i8)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_elements_kind(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *mut ElementsKind,
        args_2: *const [i8; 5],
        args_3: *mut ElementsKind,
    ) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        {
            let unused_tmp_array_for_use_macro: [Use; 4] = [
                Use::new(print_str(s as *mut ostream, message.message)),
                Use::new(print_elements_kind(s as *mut ostream, *args)),
                Use::new(print_str(s as *mut ostream, args_2 as *const i8)),
                Use::new(print_elements_kind(s as *mut ostream, *args_3)),
            ];
        }
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn comment_keyed_access_store_mode(
        this: *mut Self,
        message: MessageWithSourceLocation,
        args: *mut KeyedAccessStoreMode,
    ) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_!(
            Use::new(print_str(s as *mut ostream, message.message)),
            Use::new(print_keyed_access_store_mode(s as *mut ostream, *args))
        );
        if message.loc.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(s as *mut ostream, c" - ".as_ptr()), {
                    SourceLocation::to_string(t.p(), &raw const message.loc);
                    t.live()
                });
            }
        }
        {
            rt::temp!(t, string);
            ostringstream::str_move(t.p(), s);
            Self::emit_comment(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn load_immutable(this: *mut Self, base: *mut Node, offset: TNode<WordT>) -> TNode<RawPtrT> {
        Self::unchecked_cast::<RawPtrT>(
            this,
            Self::load_immutable_machine_type_with_offset(
                this,
                MachineTypeOf::<RawPtrT>::VALUE,
                base,
                offset.to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn unaligned_load(this: *mut Self, base: TNode<RawPtrT>, offset: TNode<IntPtrT>) -> TNode<Uint64T> {
        let mt = MachineTypeOf::<Uint64T>::VALUE;
        Self::unchecked_cast::<Uint64T>(
            this,
            Self::unaligned_load_machine_type(this, mt, base, TNode::from_t_node_int_ptr_t(offset)),
        )
    }

    pub unsafe fn atomic_add64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_add64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_add64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_add64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_sub64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_sub64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_sub64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_sub64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_and64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_and64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_and64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_and64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_or64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_or64::<IntPtrT>(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_or64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_or64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_xor64_plain_int_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<IntPtrT> {
        Self::atomic_xor64::<IntPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn atomic_xor64_plain_uint_ptr_t(
        p0: *mut Self,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> TNode<UintPtrT> {
        Self::atomic_xor64::<UintPtrT>(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    /// Calls
    #[inline]
    pub unsafe fn call_runtime_smi_name(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSReceiver>,
        args_2: TNode<Name>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_10_args(
        this: *mut Self,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_9_args(
        this: *mut Self,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_8_args(
        this: *mut Self,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_7_args(
        this: *mut Self,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_6_args(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_5_args(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(args_2),
                    implicit_cast(args_3),
                    implicit_cast(args_4),
                    implicit_cast(args_5),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(args_2),
                    implicit_cast(args_3),
                    implicit_cast(args_4),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_4_args(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(args_2),
                    implicit_cast(args_3),
                    implicit_cast(args_4),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_smi_object(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Smi>,
        args_5: TNode<HeapObject>,
        args_6: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_with_3_args(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[implicit_cast(args), implicit_cast(args_2), implicit_cast(args_3)]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_smi_object_boilerplate_description(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<ObjectBoilerplateDescription>,
        args_3: TNode<ClosureFeedbackCellArray>,
        args_4: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(TNode::<Object>::from_t_node_object_boilerplate_description(args_2)),
                    implicit_cast(TNode::<Object>::from_t_node_closure_feedback_cell_array(args_3)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_smi(
        this: *mut Self,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_string(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<String>,
        args_3: TNode<Smi>,
        args_4: TNode<String>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(TNode::<Object>::from_t_node_string(args_2)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_3)),
                    implicit_cast(TNode::<Object>::from_t_node_string(args_4)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSAny>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_2)),
                    implicit_cast(TNode::<Object>::from_t_node_heap_object(args_3)),
                    implicit_cast(TNode::<Object>::from_t_node_js_any(args_4)),
                    implicit_cast(args_5),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_function_id_tagged_index(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_2)),
                    implicit_cast(TNode::<Object>::from_t_node_heap_object(args_3)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_interceptor_info(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
        args_5: TNode<TaggedIndex>,
        args_6: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(args),
                    implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                    implicit_cast(args_3),
                    implicit_cast(args_4),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(TNode::<Object>::from_t_node_smi(args)),
                    implicit_cast(args_2),
                    implicit_cast(args_3),
                    implicit_cast(args_4),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_smi_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Smi>,
        args_2: TNode<Smi>,
        args_3: TNode<Smi>,
        args_4: TNode<Smi>,
        args_5: TNode<Smi>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(TNode::<Object>::from_t_node_smi(args)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_2)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_3)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_4)),
                    implicit_cast(TNode::<Object>::from_t_node_smi(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_object_string(
        this: *mut Self,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_runtime_tagged_index(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_runtime_impl(
                this,
                function,
                context,
                initializer_list::of(&[
                    implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                    implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                    implicit_cast(args_3),
                    implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_4)),
                    implicit_cast(TNode::<Object>::from_t_node_heap_object(args_5)),
                ]),
            ),
        )
    }

    #[inline]
    pub unsafe fn tail_call_runtime_2(this: *mut Self, function: FunctionId, context: TNode<Object>) {
        let argc: i32 = 0;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(this, function, arity, context, initializer_list::new());
    }

    #[inline]
    pub unsafe fn tail_call_runtime_object_js_any(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSProxy>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<JSAny>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSObject>,
        args_3: TNode<Object>,
        args_4: TNode<InterceptorInfo>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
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
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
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
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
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
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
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
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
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
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast(args), implicit_cast(args_2), implicit_cast(args_3)]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_smi(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Smi>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Smi>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) {
        let argc: i32 = 2;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast(args), implicit_cast(args_2)]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_runtime_feedback_vector(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Smi>,
        args_3: TNode<FeedbackVector>,
        args_4: TNode<Object>,
        args_5: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<TaggedIndex>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSAny>,
        args_5: TNode<Name>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
    pub unsafe fn tail_call_runtime_object_interceptor_info_js_any(
        this: *mut Self,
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
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
    ) {
        let argc: i32 = 3;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
    pub unsafe fn tail_call_runtime_with_arg(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
    ) {
        let argc: i32 = 1;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(this, function, arity, context, initializer_list::of(&[implicit_cast(args)]));
    }

    #[inline]
    pub unsafe fn tail_call_runtime_accessor_info(
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<HeapObject>,
        args_3: TNode<AccessorInfo>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<JSAny>,
        args_4: TNode<Object>,
    ) {
        let argc: i32 = 4;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Smi>,
        args_3: TNode<HeapObject>,
        args_4: TNode<JSObject>,
        args_5: TNode<Object>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<Object>,
        args_4: TNode<TaggedIndex>,
        args_5: TNode<HeapObject>,
    ) {
        let argc: i32 = 5;
        let arity = Self::int32_constant(this, argc);
        Self::tail_call_runtime_impl(
            this,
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
        this: *mut Self,
        function: FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<HeapObject>,
    ) {
        Self::tail_call_runtime_impl(
            this,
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
    /// If context passed to call_builtin is nullptr, it won't be passed to the
    /// builtin.
    #[inline]
    pub unsafe fn call_builtin_with_10_args(
        this: *mut Self,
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
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        let call = Self::call_stub_with_10_args(
            this,
            &callable.descriptor(),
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
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_9_args(
        this: *mut Self,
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
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        let call = Self::call_stub_with_9_args(
            this,
            &callable.descriptor(),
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
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_8_args(
        this: *mut Self,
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
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        let call = Self::call_stub_with_8_args(
            this,
            &callable.descriptor(),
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
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_7_args(
        this: *mut Self,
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
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        let call = Self::call_stub_with_7_args(
            this,
            &callable.descriptor(),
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
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_builtin(this: *mut Self, id: Builtin, context: TNode<Object>) -> TNode<Object> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(Self::builtin(this)) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = Self::switch_to_the_central_stack_if_needed(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        let call = Self::call_stub_call_interface_descriptor(this, &callable.descriptor(), target, context);
        if maybe_needs_switch {
            Self::switch_from_the_central_stack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_void(this: *mut Self, id: Builtin, context: TNode<Object>) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_stub_call_mode(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::from_t_node_code(target),
            context,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_10_args(
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_10_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_9_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_8_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_7_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_5_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_4_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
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
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_3_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_2_args(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_2_args(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_builtin_void_with_arg(
        this: *mut Self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::call_stub_r_with_arg(
            this,
            StubCallMode::CallCodeObject,
            &callable.descriptor(),
            TNode::from_t_node_code(target),
            context,
            args,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_builtin(this: *mut Self, id: Builtin, context: TNode<Object>) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_call_interface_descriptor(this, &callable.descriptor(), target, context);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_10_args(
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_with_10_args(
            this,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_with_9_args(
            this,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_with_8_args(
            this,
            &callable.descriptor(),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_with_7_args(
            this,
            &callable.descriptor(),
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
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_10_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_with_9_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_9_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_with_8_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_8_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_with_7_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_7_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_stub_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_stub_call_mode(
                this,
                StubCallMode::CallCodeObject,
                descriptor,
                TNode::from_t_node_code(target),
                context,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_10_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_10_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_9_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_9_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_8_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_8_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_7_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_7_args(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_6_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r(
                this,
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
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_5_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_5_args(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::from_t_node_smi(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_4_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_4_args(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::from_t_node_smi(target),
                context,
                args,
                args_2,
                args_3,
                args_4,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_3_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_3_args(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::from_t_node_smi(target),
                context,
                args,
                args_2,
                args_3,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_2_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_2_args(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::from_t_node_smi(target),
                context,
                args,
                args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer_with_arg(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_with_arg(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::from_t_node_smi(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_builtin_pointer(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Smi>,
        context: TNode<Object>,
    ) -> TNode<Object> {
        Self::unchecked_cast::<Object>(
            this,
            Self::call_stub_r_stub_call_mode(
                this,
                StubCallMode::CallBuiltinPointer,
                descriptor,
                TNode::from_t_node_smi(target),
                context,
            ),
        )
    }

    #[inline]
    pub unsafe fn tail_call_stub_call_interface_descriptor(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Code>,
        context: TNode<Object>,
    ) {
        Self::tail_call_stub_impl(this, descriptor, target, context, initializer_list::new());
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_10_args(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::tail_call_stub_impl(
            this,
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
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::tail_call_stub_impl(
            this,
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
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::tail_call_stub_impl(
            this,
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
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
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
        Self::tail_call_stub_impl(
            this,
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
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<ReadOnly<Undefined>>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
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
        this: *mut Self,
        builtin: Builtin,
        context: *mut Node,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let target = Self::heap_constant_no_hole(this, callable.code());
        Self::tail_call_stub_then_bytecode_dispatch_impl(
            this,
            &callable.descriptor(),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
        );
    }

    /// A specialized version of call_builtin for builtins with JS linkage.
    /// This for example takes care of computing and supplying the argument count.
    #[inline]
    pub unsafe fn call_js_builtin(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: optional<TNode<Object>>,
        receiver: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<Object> {
        // DCHECK(Builtins::has_js_linkage(builtin));
        // The receiver is also passed on the stack so needs to be included.
        // DCHECK_EQ(Builtins::get_stack_parameter_count(builtin), 1 + sizeof...(args));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(1);
        let arity = Self::int32_constant(this, argc);
        let dispatch_handle = Self::unchecked_cast_t_node::<JSDispatchHandleT, _>(
            this,
            Self::uint32_constant(this, *JSDispatchHandle::value(INVALID_DISPATCH_HANDLE_STATIC.p())),
        );
        let target = Self::heap_constant_no_hole(this, callable.code());
        cast_3!(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                new_target,
                arity,
                optional::from_value_ref(dispatch_handle),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()])
            ),
            Object
        )
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn call_js(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        // DCHECK(Builtins::IsAnyCall(builtin));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {call_builtin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(0);
        let arity = Self::int32_constant(this, argc);
        let target = Self::heap_constant_no_hole(this, callable.code());
        cast_3!(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional::from_nullopt_t(NULLOPT),
                arity,
                optional::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr()])
            ),
            JSAny
        )
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    /// Construct the given JavaScript callable through a JS Construct builtin.
    #[inline]
    pub unsafe fn construct_js(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        // DCHECK_EQ(builtin, Builtin::Construct);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(0);
        let arity = Self::int32_constant(this, argc);
        let receiver = CodeAssemblerCheckedNode::to_t_node::<JSAny>(&mut Self::cast_t_node(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole(this, callable.code());
        cast_3!(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional::from_value_3::<_, JSAny>(new_target),
                arity,
                optional::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr()])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn construct_js_with_3_args(
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(3);
        let arity = Self::int32_constant(this, argc);
        let receiver = CodeAssemblerCheckedNode::to_t_node::<JSAny>(&mut Self::cast_t_node(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole(this, callable.code());
        cast_3!(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional::from_value_3::<_, JSAny>(new_target),
                arity,
                optional::from_nullopt_t(NULLOPT),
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
        this: *mut Self,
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
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(2);
        let arity = Self::int32_constant(this, argc);
        let receiver = CodeAssemblerCheckedNode::to_t_node::<JSAny>(&mut Self::cast_t_node(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole(this, callable.code());
        cast_3!(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional::from_value_3::<_, JSAny>(new_target),
                arity,
                optional::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr(), args_2.to_node_ptr()])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn construct_js_with_arg(
        this: *mut Self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        new_target: TNode<JSAny>,
        args: TNode<Object>,
    ) -> TNode<JSAny> {
        // Consider creating a Builtins::IsAnyConstruct if we ever expect other
        // Construct builtins here.
        // DCHECK_EQ(builtin, Builtin::Construct);
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = js_parameter_count(1);
        let arity = Self::int32_constant(this, argc);
        let receiver = CodeAssemblerCheckedNode::to_t_node::<JSAny>(&mut Self::cast_t_node(
            this,
            Self::load_root(this, RootIndex::UndefinedValue),
            rt::EMPTY.as_ptr(),
        ));
        let target = Self::heap_constant_no_hole(this, callable.code());
        cast_3!(
            this,
            Self::call_js_stub_impl(
                this,
                &callable.descriptor(),
                TNode::from_t_node_code(target),
                TNode::from_t_node_context(context),
                function,
                optional::from_value_3::<_, JSAny>(new_target),
                arity,
                optional::from_nullopt_t(NULLOPT),
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()])
            ),
            JSAny
        )
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
    ) -> *mut Node {
        Self::call_c_function_with_args(this, function, return_type, initializer_list::new())
    }

    /// Call to a C function without a function discriptor on AIX.
    #[inline]
    pub unsafe fn call_c_function_without_function_descriptor_machine_type(
        this: *mut Self,
        function: *mut Node,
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
    ) -> *mut Node {
        Self::call_c_function_without_function_descriptor(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_4),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_5),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_6),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_7),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_8),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_9),
            ]),
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn call_c_function_with_caller_saved_registers_machine_type_node(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair<MachineType, TNode<IntPtrT>>,
        cargs_2: pair<MachineType, TNode<IntPtrT>>,
    ) -> *mut Node {
        Self::call_c_function_with_caller_saved_registers(
            this,
            function,
            return_type,
            mode,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_2),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_stub_call_mode(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(this, call_mode, descriptor, target, context, initializer_list::new())
    }

    #[inline]
    pub unsafe fn call_stub_r_with_10_args(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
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
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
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
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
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
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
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
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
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
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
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
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        Self::call_stub_r_impl(
            this,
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

impl TypedCodeAssemblerVariable<HeapObject> {
    #[inline]
    pub unsafe fn value_heap_object(this: *const Self) -> TNode<HeapObject> {
        TNode::unchecked_cast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }
}

impl TypedCodeAssemblerVariable<IntPtrT> {
    #[inline]
    pub unsafe fn value_int_ptr_t(this: *const Self) -> TNode<IntPtrT> {
        TNode::unchecked_cast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }
}

impl TypedCodeAssemblerVariable<Object> {
    #[inline]
    pub unsafe fn value_object(this: *const Self) -> TNode<Object> {
        TNode::unchecked_cast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }

    #[inline]
    pub unsafe fn assign_object(this: *mut Self, variable: *const Self) {
        CodeAssemblerVariable::bind(this as *mut CodeAssemblerVariable, Self::value_object(variable).to_node_ptr());
    }
}

impl TypedCodeAssemblerVariable<Smi> {
    #[inline]
    pub unsafe fn value_smi(this: *const Self) -> TNode<Smi> {
        TNode::unchecked_cast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }
}
