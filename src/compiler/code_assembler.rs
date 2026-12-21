// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.cc, src/compiler/code-assembler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{MB, SMI_SHIFT_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::deque::deque;
use crate::lib::functional::function_6;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapNodeCodeAssemblerVariableImpl, MapNodeVector, ne};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetCodeAssemblerVariableImpl;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_79_VALUE, source_location};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::thread::yield_;
use crate::lib::tree::{TreeNodeNodeCodeAssemblerVariableImpl, ne_tree_const_iterator};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorNodeVector, VectorStrPairI32, vector};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_eq_2, v8_fatal};
use crate::src::base::macros::{Use, arraysize, arraysize_2, bit_cast, use_};
use crate::src::base::platform::platform::OS;
use crate::src::base::small_vector::{New, SmallVector};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::code_stub_assembler::HasValue;
use crate::src::codegen::compiler::{CompilationJobStatus, TurbofanCompilationJob};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2, JSTrampolineDescriptor,
    MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, can_be_tagged_pointer};
use crate::src::codegen::signature::MachineSignature;
use crate::src::codegen::tnode::{
    BoolT, Float16RawBitsT, Float32T, Float64T, I8x16T, Int32T, Int64T, IntPtrT, IntegralT, JSDispatchHandleT,
    MachineTypeOf, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, PairT, RawPtrT,
    TNode, Uint16T, Uint32T, Uint64T, Uint8T, UintPtrT, Word32T, Word64T, WordT,
};
use crate::src::common::globals::{
    AllocationType, BranchHint, GotoHint, JS_CALL_CLOSURE_PARAMETER_INDEX, SaveFPRegsMode, StubCallMode,
    js_parameter_count,
};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::globals::MemoryAccessKind;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{AtomicLoadParameters, AtomicStoreParameters, TruncateKind};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, Int32Matcher, Int64Matcher, ValueMatcher};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel, RawMachineLabelType};
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::copies::lib::memory::make_unique_code_assembler_exception_handler_label;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::casting;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, NumberDictionary};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_instruction_stream};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collection::{JSMapIterator, JSWeakCollection};
use crate::src::objects::js_function::{JSFunction, JSWrappedFunction};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp};
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::map::Map;
use crate::src::objects::microtask::Microtask;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{TaggedSmi, Weak};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Number, Union, Union3, Union4, UnionHeapObject};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneSetCodeAssemblerVariableImpl;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "builtins")]
use crate::src::base::macros::implicit_cast;
#[cfg(feature = "builtins")]
use crate::src::ic::accessor_assembler::{CallRuntime, TailCallRuntime};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::bit_cast_2;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::ExternalPointerHandleT;
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckBounds {
    Always,
    DebugOnly,
}

#[inline]
pub unsafe fn needs_bounds_check(check_bounds: CheckBounds) -> bool {
    match check_bounds {
        CheckBounds::Always => true,
        CheckBounds::DebugOnly => false,
    }
}

impl StoreToObjectWriteBarrier {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::None as i32 || number > Self::Full as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreToObjectWriteBarrier {
    None,
    Map,
    Full,
}

/// A "public" interface used by components outside of compiler directory to
/// create code objects with TurboFan's backend. This class is mostly a thin
/// shim around the RawMachineAssembler, and its primary job is to ensure that
/// the innards of the RawMachineAssembler and other compiler implementation
/// details don't leak outside of the compiler directory.
///
/// V8 components that need to generate low-level code using this interface
/// should include this header--and this header only--from the compiler
/// directory (this is actually enforced). Since all interesting data
/// structures are forward declared, it's not possible for clients to peek
/// inside the compiler internals.
///
/// In addition to providing isolation between TurboFan and code generation
/// clients, CodeAssembler also provides an abstraction for creating variables
/// and enhanced Label functionality to merge variable values along paths where
/// they have differing values, including loops.
///
/// The CodeAssembler itself is stateless (and instances are expected to be
/// temporary-scoped and short-lived); all its state is encapsulated into
/// a CodeAssemblerState instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssembler {
    pub state: Ptr<CodeAssemblerState>,
}
const _: () = assert!(CodeAssembler::TARGET_PARAMETER_INDEX == -1);

/// A scheduler to ensure deterministic builtin compilation regardless of
/// v8_flags.concurrent_builtin_generation.
///
/// Builtin jobs are compiled in three (3) stages: prepare_job, execute_job, and
/// finalize_job.
///
/// prepare_job and finalize_job may allocate on the heap and must run on the
/// main thread. execute_job only allocates in the job's Zone and may run on a
/// helper thread. To ensure deterministic builds, there must be a total order
/// of all heap allocations across all spaces. In other words, there must be a
/// single total order of prepare_job and finalize_job calls.
///
/// This order is enforced by batching according to zone size. For each batch,
///
///   1. In ascending order of job->FinalizeOrder(), call PrepareJob for each
///      job.
///   2. Call ExecuteJob for each job in the batch in any order, possibly in
///      parallel.
///   3. In ascending order of job->FinalizeOrder(), call FinalizeJob for each
///      job.
///
/// Example use:
///
/// BuiltinCompilationScheduler scheduler;
/// scheduler.compile_code(job1);
/// scheduler.compile_code(job2);
/// scheduler.await_and_finalize_current_batch();
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinCompilationScheduler {
    pub builtins_installed_count: i32,
    /// The sum of the size of Zones of all queued jobs.
    pub current_batch_zone_size: usize,
    /// Only used when !v8_flags.concurrent_builtin_generation. Used to keep the
    /// allocation order identical between generating builtins concurrently and
    /// non-concurrently for reproducible builds.
    pub main_thread_output_queue: deque<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
}

impl BuiltinCompilationScheduler {
    #[inline]
    pub unsafe fn builtins_installed_count(&self) -> i32 { self.builtins_installed_count }
}

impl rt::Destroy for BuiltinCompilationScheduler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinCompilationScheduler) { BuiltinCompilationScheduler::destroy(&*this) }
}

// ===========================================================================
// Base Assembler
// ===========================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCheckedNode<PreviousType, const FROM_TYPED: bool, const ALLOW_DOWNCAST_TO_TRUSTED: bool = false>
{
    pub node: Ptr<Node>,
    pub _of: PhantomData<PreviousType>,
}

impl<PreviousType: Copy, const FROM_TYPED: bool, const ALLOW_DOWNCAST_TO_TRUSTED: bool>
    CodeAssemblerCheckedNode<PreviousType, FROM_TYPED, ALLOW_DOWNCAST_TO_TRUSTED>
{
    #[inline]
    pub unsafe fn new(node: Ptr<Node>, p2: Ptr<CodeAssembler>, p3: Ptr<i8>) -> Self { Self { node, _of: PhantomData } }

    #[inline]
    pub unsafe fn to_t_node<A: Copy>(&self) -> TNode<A> {
        // TODO(olivf): Provide a safe sbx_cast like in C++.
        // Trusted objects can only be cast with trusted_cast. But proceed with
        // caution, there is no safety net!
        TNode::unchecked_cast(self.node)
    }
}

/// Hack for supporting SourceLocation alongside template packs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageWithSourceLocation {
    pub message: Ptr<i8>,
    pub loc: SourceLocation,
}

impl MessageWithSourceLocation {
    /// Allow implicit construction, necessary for the hack.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new(message: Ptr<i8>, loc: SourceLocation) -> Self { Self { message, loc } }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn new(state: Ptr<CodeAssemblerState>) -> Self { Self { state } }
}

#[cfg(not(feature = "libv8.so"))]
impl BuiltinCompilationScheduler {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self { builtins_installed_count: 0, current_batch_zone_size: 0, main_thread_output_queue: deque::new() }
    }
}

impl CodeAssembler {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn trusted_cast_impl(
        &self,
        value: Ptr<Node>,
        location: Ptr<i8>,
    ) -> CodeAssemblerCheckedNode<Object, false, true> {
        CodeAssemblerCheckedNode::new(value, self.p(), location)
    }

    #[inline]
    pub unsafe fn trusted_cast_impl_t_node<T: Copy>(
        &self,
        value: TNode<T>,
        location: Ptr<i8>,
    ) -> CodeAssemblerCheckedNode<T, true, true> {
        CodeAssemblerCheckedNode::new(value.to_node_ptr(), self.p(), location)
    }

    #[inline]
    pub unsafe fn unchecked_cast<T: Copy>(&self, value: Ptr<Node>) -> TNode<T> { TNode::unchecked_cast(value) }

    #[inline]
    pub unsafe fn unchecked_cast_t_node<T: Copy, U: Copy>(&self, value: TNode<U>) -> TNode<T> {
        TNode::unchecked_cast(value.to_node_ptr())
    }

    /// reinterpret_cast<T>(v) has the power to cast even when the type of v is
    /// unrelated to T. Use with care.
    #[inline]
    pub unsafe fn reinterpret_cast<T: Copy>(&self, value: Ptr<Node>) -> TNode<T> { TNode::unchecked_cast(value) }

    #[inline]
    pub unsafe fn cast_t_node<T: Copy>(&self, value: TNode<T>, location: Ptr<i8>) -> CodeAssemblerCheckedNode<T, true> {
        CodeAssemblerCheckedNode::new(value.to_node_ptr(), self.p(), location)
    }

    /// Since TrustedCasts are inherently unsafe the "legitimation" shall document
    /// the reasoning behind its safe use.
    #[inline]
    pub unsafe fn trusted_cast<T: Copy, U: Copy>(
        &self,
        value: TNode<U>,
        legitimation: Ptr<i8>,
        location: Ptr<i8>,
    ) -> TNode<T> {
        Ptr::to(&mut self.trusted_cast_impl_t_node(value, location)).to_t_node::<T>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn trusted_cast_node<T: Copy>(
        &self,
        value: Ptr<Node>,
        legitimation: Ptr<i8>,
        location: Ptr<i8>,
    ) -> TNode<T> {
        Ptr::to(&mut self.trusted_cast_impl(value, location)).to_t_node::<T>()
    }

    #[inline]
    pub unsafe fn smi_constant(&self, value: u32) -> TNode<Smi> { self.smi_constant_i32(value as i32) }

    #[inline]
    pub unsafe fn heap_constant_no_hole<Type: Copy, T: Copy>(&self, object: T) -> TNode<Type>
    where
        Handle_2<HeapObject>: New<T, Type>,
    {
        self.unchecked_cast_t_node::<Type, _>(
            self.untyped_heap_constant_no_hole(<Handle_2<HeapObject> as New<T, Type>>::new(object)),
        )
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(&self, value: i32, loc: SourceLocation) -> TNode<T> {
        rt::object!(message = stringstream::construct());
        print_str(message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Parameter ".p()).shl_i32(value);
        if loc.to_bool() {
            print_str(
                print_str(
                    print_str(message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" at ".p()),
                    loc.file_name(),
                ),
                c":".p(),
            )
            .shl_usize(loc.line());
        }
        let buf_size: usize = {
            rt::object!(string, t = message.str());
            t.size().wrapping_add(1)
        };
        let message_dup = self.zone().allocate_array::<i8>(buf_size);
        {
            rt::object!(string, t = message.str());
            rt::snprintf(message_dup, buf_size, c"%s".p(), rt::va!(t.c_str()));
        }
        Ptr::to(&mut self.cast(self.untyped_parameter(value), message_dup)).to_t_node::<T>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn parameter_2<T: Copy>(&self, value: i32, loc: SourceLocation) -> TNode<T> {
        rt::object!(message = stringstream::construct());
        print_str(message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Parameter ".p()).shl_i32(value);
        if loc.to_bool() {
            print_str(
                print_str(
                    print_str(message.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" at ".p()),
                    loc.file_name(),
                ),
                c":".p(),
            )
            .shl_usize(loc.line());
        }
        let buf_size: usize = {
            rt::object!(string, t = message.str());
            t.size().wrapping_add(1)
        };
        let message_dup = self.zone().allocate_array::<i8>(buf_size);
        {
            rt::object!(string, t = message.str());
            rt::snprintf(message_dup, buf_size, c"%s".p(), rt::va!(t.c_str()));
        }
        self.trusted_cast_node::<T>(
            self.untyped_parameter(value),
            c"TODO: Should we check parameters?".p(),
            message_dup,
        )
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(&self, value: i32) -> TNode<T> {
        self.unchecked_cast::<T>(self.untyped_parameter(value))
    }

    #[inline]
    pub unsafe fn comment(&self, message: MessageWithSourceLocation, args: Ptr<Ptr<i8>>) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        rt::object!(s = ostringstream::construct());
        use_!(Use::new(print_str(s.cast(), message.message)), Use::new(print_str(s.cast(), *args)));
        if message.loc.to_bool() {
            let a = print_str(s.cast(), c" - ".p());
            rt::object!(string, t = message.loc.to_string());
            print_string(a, t);
        }
        rt::object!(string, t = s.str_move());
        self.emit_comment(t);
    }

    #[inline]
    pub unsafe fn load<Type: Copy, T: Copy>(&self, base: Ptr<Node>) -> TNode<Type>
    where
        T: HasValue,
    {
        self.unchecked_cast::<Type>(self.load_machine_type(<T as HasValue>::value(), base))
    }

    #[inline]
    pub unsafe fn load_with_offset<Type: Copy, T: Copy>(&self, base: Ptr<Node>, offset: TNode<WordT>) -> TNode<Type>
    where
        T: HasValue,
    {
        self.unchecked_cast::<Type>(self.load_machine_type_with_offset(
            <T as HasValue>::value(),
            base,
            offset.to_node_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn atomic_load<Type: Copy>(
        &self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Type>
    where
        MachineTypeOf<Type>: HasValue,
    {
        self.unchecked_cast::<Type>(self.atomic_load_machine_type(
            <MachineTypeOf<Type> as HasValue>::value(),
            order,
            base,
            offset,
        ))
    }

    /// Projections
    #[inline]
    pub unsafe fn projection<const INDEX: i32, T1: Copy, T2: Copy, T: Copy>(
        &self,
        value: TNode<PairT<T1, T2>>,
    ) -> TNode<T> {
        self.unchecked_cast::<T>(self.projection_i32(INDEX, value.to_node_ptr()))
    }

    /// Calls
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_with_2_args_2<T_2: Copy, T: Copy, U: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        self.unchecked_cast::<T_2>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_t_node<T_2: Copy, T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        self.unchecked_cast::<T_2>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(args_2),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node_function_id<T: Copy, U: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<Object>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast(args_3),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_with_4_args_2<T_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V> + New<TNode<W>, W>,
    {
        self.unchecked_cast::<T_2>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
                implicit_cast(<TNode<Object> as New<TNode<W>, W>>::new(args_4)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node_t_node<T: Copy, U: Copy, V: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<Object>,
        args_4: TNode<V>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast(args_3),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_4)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_with_arg_2<T_2: Copy, T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        self.unchecked_cast::<T_2>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args))]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_object<T_2: Copy, T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> TNode<T_2>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        self.unchecked_cast::<T_2>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(args_2),
                implicit_cast(args_3),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_object_object<T: Copy, U: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(args_2),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_t_node_object<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_function_id_object<T: Copy, U: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(args_2),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_3)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_4)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_with_2_args<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> TNode<T> {
        self.unchecked_cast::<T>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[implicit_cast(args), implicit_cast(args_2)]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_with_arg<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
    ) -> TNode<T> {
        self.unchecked_cast::<T>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[implicit_cast(args)]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_with_3_args_2<T: Copy, U: Copy, V: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
            ]),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_runtime_object_function_id_js_any<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<TaggedIndex>,
        args_4: TNode<T>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<T>, T>,
    {
        self.unchecked_cast::<Object>(self.call_runtime_impl(
            function,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(args_2),
                implicit_cast(TNode::<Object>::from_t_node_tagged_index(args_3)),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_4)),
            ]),
        ))
    }

    #[inline]
    pub unsafe fn call_runtime<T: Copy>(&self, function: FunctionId, context: TNode<Object>) -> TNode<T> {
        self.unchecked_cast::<T>(self.call_runtime_impl(function, context, initializer_list::new()))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_with_2_args_2<T: Copy, U: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        let argc: i32 = 2;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_with_4_args_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V> + New<TNode<W>, W>,
    {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
                implicit_cast(<TNode<Object> as New<TNode<W>, W>>::new(args_4)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime<T: Copy, U: Copy, V: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
        args_4: TNode<V>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        let argc: i32 = 4;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(args_2),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_4)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_function_id<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 2;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(args_2),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_with_arg_2<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 1;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args))]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_function_id<T: Copy, U: Copy, V: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        let argc: i32 = 5;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_4)),
                implicit_cast(args_5),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_object<T: Copy, U: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
    {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(args),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_3)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_with_3_args_2<T: Copy, U: Copy, V: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) where
        TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U> + New<TNode<V>, V>,
    {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(<TNode<Object> as New<TNode<U>, U>>::new(args_2)),
                implicit_cast(<TNode<Object> as New<TNode<V>, V>>::new(args_3)),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id_t_node<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args)),
                implicit_cast(args_2),
                implicit_cast(args_3),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_object_function_id_js_any<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<T>,
        args_3: TNode<Object>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_2)),
                implicit_cast(args_3),
            ]),
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_runtime_t_node_js_any<T: Copy>(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
    ) where
        TNode<Object>: New<TNode<T>, T>,
    {
        let argc: i32 = 3;
        let arity = self.int32_constant(argc);
        self.tail_call_runtime_impl(
            function,
            arity,
            context,
            initializer_list::of(&[
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(args_2),
                implicit_cast(<TNode<Object> as New<TNode<T>, T>>::new(args_3)),
            ]),
        );
    }

    ///
    /// If context passed to CallBuiltin is nullptr, it won't be passed to the
    /// builtin.
    #[inline]
    pub unsafe fn call_builtin_with_arg<T_2: Copy, T: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<T_2> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_arg::<T_2, _>(Ptr::to(&mut callable.descriptor()), target, context, args);
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_2_args<T_2: Copy, T: Copy, U: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> TNode<T_2> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call =
            self.call_stub_with_2_args::<T_2, _, _>(Ptr::to(&mut callable.descriptor()), target, context, args, args_2);
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_3_args<T_2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<T_2> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_3_args::<T_2, _, _, _>(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_4_args<T_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> TNode<T_2> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_4_args::<T_2, _, _, _, _>(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin_with_5_args<T_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) -> TNode<T_2> {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use call_js_builtin instead");
        let mut old_sp = TNode::<RawPtrT>::new();
        let maybe_needs_switch =
            BuiltinLookup::is_wasm_builtin_id(self.builtin()) && !BuiltinLookup::is_wasm_builtin_id(id);
        if maybe_needs_switch {
            old_sp = self.switch_to_the_central_stack_if_needed();
        }
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        let call = self.call_stub_with_5_args::<T_2, _, _, _, _, _>(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn call_builtin<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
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
        let call = self.call_stub(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        if maybe_needs_switch {
            self.switch_from_the_central_stack(old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_3_args(Ptr::to(&mut callable.descriptor()), target, context, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_5_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_5_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_2_args<T: Copy, U: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_2_args(Ptr::to(&mut callable.descriptor()), target, context, args, args_2);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_arg<T: Copy>(&self, id: Builtin, context: TNode<Object>, args: TNode<T>) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_arg(Ptr::to(&mut callable.descriptor()), target, context, args);
    }

    #[inline]
    pub unsafe fn tail_call_builtin_with_4_args<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_4_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        id: Builtin,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<W>,
        args_6: TNode<X>,
    ) {
        // DCHECK_WITH_MSG(!Builtins::has_js_linkage(id), "Use tail_call_js_builtin instead");
        // Tail calling from a wasm builtin to a non-wasm builtin is not supported
        // because of stack switching. Use a call instead so that we switch to the
        // central stack and back if needed.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(builtin()) || wasm::BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    //
    // If context passed to call_stub is nullptr, it won't be passed to the stub.

    #[inline]
    pub unsafe fn call_stub_with_arg<T_2: Copy, T: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> TNode<T_2> {
        self.unchecked_cast::<T_2>(self.call_stub_r_with_arg(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_2_args<T_2: Copy, T: Copy, U: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> TNode<T_2> {
        self.unchecked_cast::<T_2>(self.call_stub_r_with_2_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_3_args<T_2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<T_2> {
        self.unchecked_cast::<T_2>(self.call_stub_r_with_3_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_4_args<T_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
    ) -> TNode<T_2> {
        self.unchecked_cast::<T_2>(self.call_stub_r_with_4_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
        ))
    }

    #[inline]
    pub unsafe fn call_stub_with_5_args<T_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
    ) -> TNode<T_2> {
        self.unchecked_cast::<T_2>(self.call_stub_r_with_5_args(
            StubCallMode::CallCodeObject,
            descriptor,
            TNode::from_t_node_code(target),
            context,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        ))
    }

    #[inline]
    pub unsafe fn call_stub<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
    ) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.call_stub_r(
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
        ))
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        self.tail_call_stub_impl(
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr(), args_3.to_node_ptr()]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_5_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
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
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_2_args<T: Copy, U: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) {
        self.tail_call_stub_impl(
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_arg<T: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
    ) {
        self.tail_call_stub_impl(descriptor, target, context, initializer_list::of(&[args.to_node_ptr()]));
    }

    #[inline]
    pub unsafe fn tail_call_stub_with_4_args<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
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
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_stub<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<Object>,
        args_3: TNode<U>,
        args_4: TNode<V>,
        args_5: TNode<W>,
        args_6: TNode<X>,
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
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_builtin<T: Copy>(
        &self,
        builtin: Builtin,
        context: Ptr<Node>,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<T>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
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
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch_node<T: Copy>(
        &self,
        builtin: Builtin,
        context: Ptr<Node>,
        args: TNode<JSAny>,
        args_2: TNode<Word32T>,
        args_3: TNode<T>,
        args_4: TNode<Object>,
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
            ]),
        );
    }

    #[inline]
    pub unsafe fn tail_call_builtin_then_bytecode_dispatch<T: Copy, U: Copy, V: Copy>(
        &self,
        builtin: Builtin,
        context: Ptr<Node>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) {
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_then_bytecode_dispatch_impl(
            Ptr::to(&mut callable.descriptor()),
            target.to_node_ptr(),
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr(), args_3.to_node_ptr()]),
        );
    }

    /// LINT.IfChange
    /// Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn call_js_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> TNode<JSAny> {
        // DCHECK(Builtins::IsAnyCall(builtin));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(3);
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
    pub unsafe fn call_js_with_2_args<T: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_2: TNode<T>,
    ) -> TNode<JSAny> {
        // DCHECK(Builtins::IsAnyCall(builtin));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(2);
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
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr(), args_2.to_node_ptr()])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn call_js_with_arg<T: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
    ) -> TNode<JSAny> {
        // DCHECK(Builtins::IsAnyCall(builtin));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(1);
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
                initializer_list::of(&[receiver.to_node_ptr(), args.to_node_ptr()])
            ),
            JSAny
        )
    }

    #[inline]
    pub unsafe fn call_js_with_4_args<T: Copy>(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<JSAny>,
        args: TNode<T>,
        args_2: TNode<T>,
        args_3: TNode<T>,
        args_4: TNode<T>,
    ) -> TNode<JSAny> {
        // DCHECK(Builtins::IsAnyCall(builtin));
        // Unimplemented. Add code for switching to the central stack here if
        // needed. See {CallBuiltin} for example.
        // DCHECK(!wasm::BuiltinLookup::is_wasm_builtin_id(this->builtin()) ||
        //     wasm::BuiltinLookup::is_wasm_builtin_id(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = js_parameter_count(4);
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
                initializer_list::of(&[
                    receiver.to_node_ptr(),
                    args.to_node_ptr(),
                    args_2.to_node_ptr(),
                    args_3.to_node_ptr(),
                    args_4.to_node_ptr()
                ])
            ),
            JSAny
        )
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function_with_4_cargs<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
        cargs_4: pair<MachineType, TNode<W>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_4),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_3_cargs<T: Copy, U: Copy, V: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_5_cargs<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
        cargs_4: pair<MachineType, TNode<W>>,
        cargs_5: pair<MachineType, TNode<X>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_4),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_5),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_carg<T: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs)]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_6_cargs<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, TNode<ExternalReference>>,
        cargs_2: pair<MachineType, TNode<T>>,
        cargs_3: pair<MachineType, TNode<U>>,
        cargs_4: pair<MachineType, TNode<V>>,
        cargs_5: pair<MachineType, TNode<W>>,
        cargs_6: pair<MachineType, TNode<X>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_4),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_5),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_6),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_with_2_cargs<T: Copy, U: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
            ]),
        )
    }

    /// Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn call_c_function_with_caller_saved_registers_machine_type<T: Copy, U: Copy, V: Copy>(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair<MachineType, TNode<T>>,
        cargs_2: pair<MachineType, TNode<U>>,
        cargs_3: pair<MachineType, TNode<V>>,
    ) -> Ptr<Node> {
        self.call_c_function_with_caller_saved_registers(
            function,
            return_type,
            mode,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_2_args<T: Copy, U: Copy>(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr()]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_arg<T: Copy>(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(call_mode, descriptor, target, context, initializer_list::of(&[args.to_node_ptr()]))
    }

    #[inline]
    pub unsafe fn call_stub_r_with_3_args<T: Copy, U: Copy, V: Copy>(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
    ) -> Ptr<Node> {
        self.call_stub_r_impl(
            call_mode,
            descriptor,
            target,
            context,
            initializer_list::of(&[args.to_node_ptr(), args_2.to_node_ptr(), args_3.to_node_ptr()]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_4_args<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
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
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r_with_5_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<V>,
        args_4: TNode<W>,
        args_5: TNode<X>,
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
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_stub_r<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
        args_4: TNode<U>,
        args_5: TNode<V>,
        args_6: TNode<W>,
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
            ]),
        )
    }

    pub unsafe fn atomic_load64<Type: Copy>(
        &self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_load64(
            AtomicLoadParameters::new(MachineType::Uint64(), order, MemoryAccessKind::Normal),
            base.to_node_ptr(),
            offset.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_add64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_add64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_sub64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_sub64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_and64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_and64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_or64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_or64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_xor64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_xor64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_exchange64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_exchange64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_compare_exchange64<Type: Copy>(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        old_value: TNode<UintPtrT>,
        new_value: TNode<UintPtrT>,
        old_value_high: TNode<UintPtrT>,
        new_value_high: TNode<UintPtrT>,
    ) -> TNode<Type> {
        // This uses uint64() intentionally: atomic_compare_exchange is not implemented
        // for int64(), which is fine because the machine instruction only cares
        // about words.
        self.unchecked_cast::<Type>(self.raw_assembler().atomic_compare_exchange64(
            base.to_node_ptr(),
            offset.to_node_ptr(),
            old_value.to_node_ptr(),
            old_value_high.to_node_ptr(),
            new_value.to_node_ptr(),
            new_value_high.to_node_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn cast(&self, value: Ptr<Node>, location: Ptr<i8>) -> CodeAssemblerCheckedNode<Object, false> {
        CodeAssemblerCheckedNode::new(value, self.p(), location)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_constant(&self, value: usize) -> TNode<Uint64T> {
        self.unsigned_word64_t(TNode::from_t_node_int64_t(self.int64_constant(bit_cast::<isize, _>(value.p()))))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn unique_uint32_constant(&self, value: i32) -> TNode<Uint32T> {
        self.unsigned(TNode::from_t_node_int32_t(self.unique_int32_constant(bit_cast_2(value.p()))))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_constant(&self, value: u32) -> TNode<Uint32T> {
        self.unsigned(TNode::from_t_node_int32_t(self.int32_constant(bit_cast::<i32, _>(value.p()))))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_high_word_constant(&self, value: usize) -> TNode<Uint32T> {
        self.uint32_constant((value >> 32) as u32)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    // DCHECK_EQ(0, value & ~uint32_t{0});
    pub unsafe fn uint64_high_word_constant_no_low_word(&self, value: usize) -> TNode<Uint32T> {
        self.uint64_high_word_constant(value)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_low_word_constant(&self, value: usize) -> TNode<Uint32T> { self.uint32_constant(value as u32) }

    #[inline]
    pub unsafe fn uint_ptr_constant(&self, value: usize) -> TNode<UintPtrT> {
        self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_constant(bit_cast::<isize, _>(value.p()))))
    }

    #[inline]
    pub unsafe fn unique_uint_ptr_constant(&self, value: usize) -> TNode<UintPtrT> {
        self.unsigned_word_t(TNode::from_t_node_int_ptr_t(
            self.unique_int_ptr_constant(bit_cast::<isize, _>(value.p())),
        ))
    }

    #[inline]
    pub unsafe fn pointer_constant(&self, value: Ptr<rt::c_void>) -> TNode<RawPtrT> {
        self.reinterpret_cast::<RawPtrT>(self.int_ptr_constant(value.raw() as usize as isize).to_node_ptr())
    }

    #[inline]
    pub unsafe fn heap_constant_maybe_hole(&self, object: Handle_2<HeapObject>) -> TNode<HeapObject> {
        self.unchecked_cast_t_node::<HeapObject, _>(self.untyped_heap_constant_maybe_hole(object))
    }

    #[inline]
    pub unsafe fn int32_true_constant(&self) -> TNode<BoolT> {
        self.reinterpret_cast::<BoolT>(self.int32_constant(1).to_node_ptr())
    }

    #[inline]
    pub unsafe fn int32_false_constant(&self) -> TNode<BoolT> {
        self.reinterpret_cast::<BoolT>(self.int32_constant(0).to_node_ptr())
    }

    #[inline]
    pub unsafe fn bool_constant(&self, value: bool) -> TNode<BoolT> {
        if value { self.int32_true_constant() } else { self.int32_false_constant() }
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn external_pointer_handle_null_constant(&self) -> TNode<ExternalPointerHandleT> {
        self.reinterpret_cast::<ExternalPointerHandleT>(self.uint32_constant(0).to_node_ptr())
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn signed(&self, x: TNode<Word32T>) -> TNode<Int32T> { self.unchecked_cast_t_node::<Int32T, _>(x) }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn signed_word64_t(&self, x: TNode<Word64T>) -> TNode<Int64T> {
        self.unchecked_cast_t_node::<Int64T, _>(x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn signed_word_t(&self, x: TNode<WordT>) -> TNode<IntPtrT> {
        self.unchecked_cast_t_node::<IntPtrT, _>(x)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn unsigned(&self, x: TNode<Word32T>) -> TNode<Uint32T> { self.unchecked_cast_t_node::<Uint32T, _>(x) }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn unsigned_word64_t(&self, x: TNode<Word64T>) -> TNode<Uint64T> {
        self.unchecked_cast_t_node::<Uint64T, _>(x)
    }

    #[inline]
    pub unsafe fn unsigned_word_t(&self, x: TNode<WordT>) -> TNode<UintPtrT> {
        self.unchecked_cast_t_node::<UintPtrT, _>(x)
    }

    pub const TARGET_PARAMETER_INDEX: i32 = JS_CALL_CLOSURE_PARAMETER_INDEX;

    #[inline]
    pub unsafe fn bind_code_assembler_exception_handler_label(
        &self,
        label: Ptr<CodeAssemblerExceptionHandlerLabel>,
        phis: Ptr<TNode<JSAny>>,
    ) {
        self.bind(label.plain_label());
        label.create_phis(phis);
    }

    pub unsafe fn atomic_add_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        (*p0).atomic_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_sub_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        (*p0).atomic_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_and_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        (*p0).atomic_and(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_or_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        (*p0).atomic_or(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn atomic_xor_plain(p0: *mut Self, p1: u16, p2: usize, p3: usize, p4: usize) -> TNode<Word32T> {
        (*p0).atomic_xor(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn word_shr(&self, left: TNode<UintPtrT>, right: TNode<IntegralT>) -> TNode<UintPtrT> {
        self.unsigned_word_t(self.word_shr_word_t(TNode::from_t_node_uint_ptr_t(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_sar(&self, left: TNode<IntPtrT>, right: TNode<IntegralT>) -> TNode<IntPtrT> {
        self.signed_word_t(self.word_sar_word_t(TNode::from_t_node_int_ptr_t(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_shl(&self, left: TNode<IntPtrT>, right: TNode<IntegralT>) -> TNode<IntPtrT> {
        self.signed_word_t(self.word_shl_word_t(TNode::from_t_node_int_ptr_t(left), right))
    }

    #[inline]
    pub unsafe fn word_shl_uint_ptr_t(&self, left: TNode<UintPtrT>, right: TNode<IntegralT>) -> TNode<UintPtrT> {
        self.unsigned_word_t(self.word_shl_word_t(TNode::from_t_node_uint_ptr_t(left), right))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shl(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.word32_shl_word32_t(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shl_uint32_t(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(self.word32_shl_word32_t(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shr(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(self.word32_shr_word32_t(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_sar(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.word32_sar_word32_t(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_shl(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.word64_shl_word64_t(
            TNode::<Word64T>::from_t_node_uint64_t(left),
            TNode::<Word64T>::from_t_node_uint64_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_shr(&self, left: TNode<Int64T>, right: TNode<Uint64T>) -> TNode<Int64T> {
        self.signed_word64_t(
            self.word64_shr_word64_t(TNode::from_t_node_int64_t(left), TNode::<Word64T>::from_t_node_uint64_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_shr_uint64_t(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.word64_shr_word64_t(
            TNode::<Word64T>::from_t_node_uint64_t(left),
            TNode::<Word64T>::from_t_node_uint64_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_sar(&self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        self.signed_word64_t(
            self.word64_sar_word64_t(TNode::from_t_node_int64_t(left), TNode::from_t_node_int64_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_and(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.word64_and_word64_t(
            TNode::<Word64T>::from_t_node_uint64_t(left),
            TNode::<Word64T>::from_t_node_uint64_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_xor(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.word64_xor_word64_t(
            TNode::<Word64T>::from_t_node_uint64_t(left),
            TNode::<Word64T>::from_t_node_uint64_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word64_not(&self, value: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.word64_not_word64_t(TNode::<Word64T>::from_t_node_uint64_t(value)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_and(&self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(
            self.word_and_word_t(TNode::from_t_node_int_ptr_t(left), TNode::from_t_node_int_ptr_t(right)),
        )
    }

    #[inline]
    pub unsafe fn word_and_uint_ptr_t(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        self.unsigned_word_t(
            self.word_and_word_t(TNode::from_t_node_uint_ptr_t(left), TNode::from_t_node_uint_ptr_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_and(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.word32_and_2_word32_ts(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_and_uint32_t(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(
            self.word32_and_2_word32_ts(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_or(&self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(self.word_or_word_t(TNode::from_t_node_int_ptr_t(left), TNode::from_t_node_int_ptr_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_or(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.word32_or_word32_t(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_or_uint32_t(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(self.word32_or_word32_t(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_not(&self, a: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(self.word_not_word_t(TNode::from_t_node_int_ptr_t(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_bitwise_not(&self, a: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.word32_bitwise_not_word32_t(TNode::from_t_node_int32_t(a)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_or_bool_t(&self, left: TNode<BoolT>, right: TNode<BoolT>) -> TNode<BoolT> {
        self.unchecked_cast_t_node::<BoolT, _>(
            self.word32_or_word32_t(TNode::from_t_node(left), TNode::from_t_node(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_and_bool_t(&self, left: TNode<BoolT>, right: TNode<BoolT>) -> TNode<BoolT> {
        self.unchecked_cast_t_node::<BoolT, _>(
            self.word32_and_2_word32_ts(TNode::from_t_node(left), TNode::from_t_node(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int32_add(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.int32_add_word32_t(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_add(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(self.int32_add_word32_t(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_sub(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(self.int32_sub_word32_t(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int32_sub(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.int32_sub_word32_t(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int32_mul(&self, left: TNode<Int32T>, right: TNode<Int32T>) -> TNode<Int32T> {
        self.signed(self.int32_mul_word32_t(TNode::from_t_node_int32_t(left), TNode::from_t_node_int32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint32_mul(&self, left: TNode<Uint32T>, right: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unsigned(self.int32_mul_word32_t(TNode::from_t_node_uint32_t(left), TNode::from_t_node_uint32_t(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_add(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(
            self.int64_add(TNode::<Word64T>::from_t_node_uint64_t(left), TNode::<Word64T>::from_t_node_uint64_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int64_sub(&self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        self.signed_word64_t(
            self.int64_sub_word64_t(TNode::from_t_node_int64_t(left), TNode::from_t_node_int64_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_sub(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.int64_sub_word64_t(
            TNode::<Word64T>::from_t_node_uint64_t(left),
            TNode::<Word64T>::from_t_node_uint64_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int64_mul(&self, left: TNode<Int64T>, right: TNode<Int64T>) -> TNode<Int64T> {
        self.signed_word64_t(
            self.int64_mul_word64_t(TNode::from_t_node_int64_t(left), TNode::from_t_node_int64_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn uint64_mul(&self, left: TNode<Uint64T>, right: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unsigned_word64_t(self.int64_mul_word64_t(
            TNode::<Word64T>::from_t_node_uint64_t(left),
            TNode::<Word64T>::from_t_node_uint64_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int_ptr_add(&self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(
            self.int_ptr_add_word_t(TNode::from_t_node_int_ptr_t(left), TNode::from_t_node_int_ptr_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int_ptr_sub(&self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(
            self.int_ptr_sub_word_t(TNode::from_t_node_int_ptr_t(left), TNode::from_t_node_int_ptr_t(right)),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn int_ptr_mul(&self, left: TNode<IntPtrT>, right: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(
            self.int_ptr_mul_word_t(TNode::from_t_node_int_ptr_t(left), TNode::from_t_node_int_ptr_t(right)),
        )
    }

    #[inline]
    pub unsafe fn uint_ptr_add(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        self.unsigned_word_t(
            self.int_ptr_add_word_t(TNode::from_t_node_uint_ptr_t(left), TNode::from_t_node_uint_ptr_t(right)),
        )
    }

    #[inline]
    pub unsafe fn uint_ptr_sub(&self, left: TNode<UintPtrT>, right: TNode<UintPtrT>) -> TNode<UintPtrT> {
        self.unsigned_word_t(
            self.int_ptr_sub_word_t(TNode::from_t_node_uint_ptr_t(left), TNode::from_t_node_uint_ptr_t(right)),
        )
    }

    #[inline]
    pub unsafe fn raw_ptr_add(&self, left: TNode<RawPtrT>, right: TNode<IntPtrT>) -> TNode<RawPtrT> {
        self.reinterpret_cast::<RawPtrT>(
            self.int_ptr_add_word_t(TNode::<WordT>::from_t_node_raw_ptr_t(left), TNode::from_t_node_int_ptr_t(right))
                .to_node_ptr(),
        )
    }

    #[inline]
    pub unsafe fn raw_ptr_sub(&self, left: TNode<RawPtrT>, right: TNode<IntPtrT>) -> TNode<RawPtrT> {
        self.reinterpret_cast::<RawPtrT>(
            self.int_ptr_sub_word_t(TNode::<WordT>::from_t_node_raw_ptr_t(left), TNode::from_t_node_int_ptr_t(right))
                .to_node_ptr(),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn raw_ptr_sub_raw_ptr_t(&self, left: TNode<RawPtrT>, right: TNode<RawPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(self.int_ptr_sub_word_t(
            TNode::<WordT>::from_t_node_raw_ptr_t(left),
            TNode::<WordT>::from_t_node_raw_ptr_t(right),
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_shr_int_ptr_t(&self, value: TNode<IntPtrT>, shift: i32) -> TNode<IntPtrT> {
        self.unchecked_cast_t_node::<IntPtrT, _>(self.word_shr_word_t_i32(TNode::from_t_node_int_ptr_t(value), shift))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word_sar_i32(&self, value: TNode<IntPtrT>, shift: i32) -> TNode<IntPtrT> {
        self.unchecked_cast_t_node::<IntPtrT, _>(self.word_sar_word_t_i32(TNode::from_t_node_int_ptr_t(value), shift))
    }

    #[inline]
    pub unsafe fn word32_and_word32_t(&self, left: TNode<Word32T>, right: i32) -> TNode<Word32T> {
        self.word32_and_2_word32_ts(left, TNode::from_t_node_int32_t(self.int32_constant(right)))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn word32_shl_i32(&self, left: TNode<Int32T>, right: i32) -> TNode<Int32T> {
        self.word32_shl(left, self.int32_constant(right))
    }

    #[inline]
    pub unsafe fn word32_equal(&self, left: TNode<Word32T>, right: i32) -> TNode<BoolT> {
        self.word32_equal_word32_t(left, TNode::from_t_node_int32_t(self.int32_constant(right)))
    }

    /// A specialized version of tail_call_builtin for builtins with JS linkage.
    /// The JS arguments (including receiver) must already be on the stack.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn tail_call_js_builtin(
        &self,
        id: Builtin,
        context: TNode<Object>,
        function: TNode<Object>,
        new_target: TNode<Object>,
        arg_count: TNode<Int32T>,
        dispatch_handle: TNode<JSDispatchHandleT>,
    ) {
        rt::dcheck!(Builtins::HasJSLinkage(id));
        // Tail calling from a wasm builtin to a JS builtin is not supported because
        // of stack switching. Use a call instead so that we switch to the central
        // stack and back if needed.
        rt::dcheck!(!BuiltinLookup::is_wasm_builtin_id(self.builtin()) || BuiltinLookup::is_wasm_builtin_id(id));
        let callable = Builtins::CallableFor(self.isolate(), id);
        let target = self.heap_constant_no_hole(callable.code());
        self.tail_call_stub_with_4_args(
            Ptr::to(&mut callable.descriptor()),
            target,
            context,
            function,
            new_target,
            arg_count,
            dispatch_handle,
        );
    }

    #[inline]
    pub unsafe fn state(&self) -> Ptr<CodeAssemblerState> { self.state }
}

impl rt::Destroy for CodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssembler) { CodeAssembler::destroy(&*this) }
}

pub type CodeAssemblerCheckedNodeSmi = CodeAssemblerCheckedNode<Union3<HeapObject, Smi, Weak<HeapObject>>, true>;

pub type CodeAssemblerCheckedNodeMap = CodeAssemblerCheckedNode<Union4<JSReceiver, Map, Tuple2, TheHole>, true>;

pub type CodeAssemblerCheckedNodeIrRegExpData = CodeAssemblerCheckedNode<Union<Smi, IrRegExpData>, true, true>;

pub type CodeAssemblerCheckedNodeTrustedFixedArray =
    CodeAssemblerCheckedNode<Union<Smi, TrustedFixedArray>, true, true>;

macro_rules! cast {
    ($this:expr, $x:expr, $t:ty, $t_2:ty) => {
        Ptr::to(&mut $this.cast_t_node::<$t>($x, Ptr::new(rt::EMPTY.as_ptr()))).to_t_node::<$t_2>()
    };
    ($this:expr, $x:expr, $t:ty) => {
        Ptr::to(&mut $this.cast($x, Ptr::new(rt::EMPTY.as_ptr()))).to_t_node::<$t>()
    };
    ($this:expr, $x:expr) => {
        (*$this.this_).cast_t_node::<crate::src::objects::objects::Object>($x, Ptr::new(rt::EMPTY.as_ptr()))
    };
}
pub(crate) use cast;

macro_rules! cast_2 {
    ($this:expr, $x:expr, $t:ty, $t_2:ty) => {
        Ptr::to(&mut (*$this.this_).cast_t_node::<$t>($x, Ptr::new(rt::EMPTY.as_ptr()))).to_t_node::<$t_2>()
    };
}
pub(crate) use cast_2;

rt::forward!(CodeAssembler as Parameter<AccessorInfo>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<AccessorInfo> = Self::parameter::<AccessorInfo>);
rt::forward!(CodeAssembler as Parameter<AllocationSite>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<AllocationSite> = Self::parameter::<AllocationSite>);
rt::forward!(CodeAssembler as Parameter<ArrayBoilerplateDescription>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<ArrayBoilerplateDescription> = Self::parameter::<ArrayBoilerplateDescription>);
rt::forward!(CodeAssembler as Parameter<Boolean>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Boolean> = Self::parameter::<Boolean>);
rt::forward!(CodeAssembler as Parameter<Context>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Context> = Self::parameter::<Context>);
rt::forward!(CodeAssembler as Parameter<DataHandler>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<DataHandler> = Self::parameter::<DataHandler>);
rt::forward!(CodeAssembler as Parameter<EphemeronHashTable>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<EphemeronHashTable> = Self::parameter::<EphemeronHashTable>);
rt::forward!(CodeAssembler as Parameter<FeedbackCell>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<FeedbackCell> = Self::parameter::<FeedbackCell>);
rt::forward!(CodeAssembler as Parameter<FeedbackVector>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<FeedbackVector> = Self::parameter::<FeedbackVector>);
rt::forward!(CodeAssembler as Parameter<FixedArray>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<FixedArray> = Self::parameter::<FixedArray>);
rt::forward!(CodeAssembler as Parameter<FixedArrayBase>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<FixedArrayBase> = Self::parameter::<FixedArrayBase>);
rt::forward!(CodeAssembler as Parameter<GlobalDictionary>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<GlobalDictionary> = Self::parameter::<GlobalDictionary>);
rt::forward!(CodeAssembler as Parameter<HeapObject>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<HeapObject> = Self::parameter::<HeapObject>);
rt::forward!(CodeAssembler as Parameter<JSArray>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSArray> = Self::parameter::<JSArray>);
rt::forward!(CodeAssembler as Parameter<JSAsyncFunctionObject>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSAsyncFunctionObject> = Self::parameter::<JSAsyncFunctionObject>);
rt::forward!(CodeAssembler as Parameter<JSAsyncGeneratorObject>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSAsyncGeneratorObject> = Self::parameter::<JSAsyncGeneratorObject>);
rt::forward!(CodeAssembler as Parameter<JSFunction>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSFunction> = Self::parameter::<JSFunction>);
rt::forward!(CodeAssembler as Parameter<JSGeneratorObject>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSGeneratorObject> = Self::parameter::<JSGeneratorObject>);
rt::forward!(CodeAssembler as Parameter<JSMapIterator>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSMapIterator> = Self::parameter::<JSMapIterator>);
rt::forward!(CodeAssembler as Parameter<JSObject>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSObject> = Self::parameter::<JSObject>);
rt::forward!(CodeAssembler as Parameter<JSPrimitiveWrapper>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSPrimitiveWrapper> = Self::parameter::<JSPrimitiveWrapper>);
rt::forward!(CodeAssembler as Parameter<JSPromise>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSPromise> = Self::parameter::<JSPromise>);
rt::forward!(CodeAssembler as Parameter<JSProxy>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSProxy> = Self::parameter::<JSProxy>);
rt::forward!(CodeAssembler as Parameter<JSReceiver>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSReceiver> = Self::parameter::<JSReceiver>);
rt::forward!(CodeAssembler as Parameter<JSRegExp>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSRegExp> = Self::parameter::<JSRegExp>);
rt::forward!(CodeAssembler as Parameter<JSWeakCollection>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSWeakCollection> = Self::parameter::<JSWeakCollection>);
rt::forward!(CodeAssembler as Parameter<JSWrappedFunction>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSWrappedFunction> = Self::parameter::<JSWrappedFunction>);
rt::forward!(CodeAssembler as Parameter<Map>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Map> = Self::parameter::<Map>);
rt::forward!(CodeAssembler as Parameter<Microtask>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Microtask> = Self::parameter::<Microtask>);
rt::forward!(CodeAssembler as Parameter<Name>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Name> = Self::parameter::<Name>);
rt::forward!(CodeAssembler as Parameter<NameDictionary>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<NameDictionary> = Self::parameter::<NameDictionary>);
rt::forward!(CodeAssembler as Parameter<NativeContext>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<NativeContext> = Self::parameter::<NativeContext>);
rt::forward!(CodeAssembler as Parameter<NumberDictionary>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<NumberDictionary> = Self::parameter::<NumberDictionary>);
rt::forward!(CodeAssembler as Parameter<Object>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Object> = Self::parameter::<Object>);
rt::forward!(CodeAssembler as Parameter<ObjectBoilerplateDescription>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<ObjectBoilerplateDescription> = Self::parameter::<ObjectBoilerplateDescription>);
rt::forward!(CodeAssembler as Parameter<OrderedHashMap>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<OrderedHashMap> = Self::parameter::<OrderedHashMap>);
rt::forward!(CodeAssembler as Parameter<OrderedHashSet>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<OrderedHashSet> = Self::parameter::<OrderedHashSet>);
rt::forward!(CodeAssembler as Parameter<RegExpMatchInfo>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<RegExpMatchInfo> = Self::parameter::<RegExpMatchInfo>);
rt::forward!(CodeAssembler as Parameter<SharedFunctionInfo>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<SharedFunctionInfo> = Self::parameter::<SharedFunctionInfo>);
rt::forward!(CodeAssembler as Parameter<String>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<String> = Self::parameter::<String>);
rt::forward!(CodeAssembler as Parameter<SwissNameDictionary>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<SwissNameDictionary> = Self::parameter::<SwissNameDictionary>);
rt::forward!(CodeAssembler as Parameter<Symbol>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Symbol> = Self::parameter::<Symbol>);
rt::forward!(CodeAssembler as Parameter<TaggedIndex>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<TaggedIndex> = Self::parameter::<TaggedIndex>);
rt::forward!(CodeAssembler as Parameter<TransitionArray>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<TransitionArray> = Self::parameter::<TransitionArray>);

impl<T: Copy, U: Copy> Parameter<Union<T, U>> for CodeAssembler {
    #[inline(always)]
    unsafe fn parameter(&self, value: i32, loc: SourceLocation) -> TNode<Union<T, U>> {
        CodeAssembler::parameter::<Union<T, U>>(self, value, loc)
    }
}

rt::forward!(CodeAssembler as Parameter<JSAnyNotSmi>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSAnyNotSmi> = Self::parameter::<JSAnyNotSmi>);
rt::forward!(CodeAssembler as Parameter<JSAny>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<JSAny> = Self::parameter::<JSAny>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<BytecodeArray>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<BytecodeArray> = Self::parameter_2::<BytecodeArray>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as Parameter<Smi>: parameter(&self, value: i32, loc: SourceLocation) -> TNode<Smi> = Self::parameter_2::<Smi>);

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy> CallRuntime<T, U, Object, TNode<T>, TNode<U>, TNode<Object>> for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
{
    #[inline(always)]
    unsafe fn call_runtime(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<T>,
        args_2: TNode<U>,
        args_3: TNode<Object>,
    ) -> TNode<Object> {
        CodeAssembler::call_runtime_t_node_function_id::<T, U>(self, function, context, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<JSWeakCollection, Object, Smi, TNode<JSWeakCollection>, TNode<Object>, TNode<Smi>>: call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<JSWeakCollection>, args_2: TNode<Object>, args_3: TNode<Smi>) -> TNode<Object> = Self::call_runtime_object_object_object::<JSWeakCollection, Smi>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<JSAny, Object, JSAny, TNode<JSAny>, TNode<Object>, TNode<JSAny>>: call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<Object>, args_3: TNode<JSAny>) -> TNode<Object> = Self::call_runtime_object_object_object::<JSAny, JSAny>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<Object, TaggedIndex, HeapObject, TNode<Object>, TNode<TaggedIndex>, TNode<HeapObject>>: call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<Object>, args_2: TNode<TaggedIndex>, args_3: TNode<HeapObject>) -> TNode<Object> = Self::call_runtime_tagged_index);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<Smi, Name, HeapObject, TNode<Smi>, TNode<Name>, TNode<HeapObject>>: call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<Smi>, args_2: TNode<Name>, args_3: TNode<HeapObject>) -> TNode<Object> = Self::call_runtime_with_3_args_2::<Smi, Name, HeapObject>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<String, Smi, Smi, TNode<String>, TNode<Smi>, TNode<Smi>>: call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<String>, args_2: TNode<Smi>, args_3: TNode<Smi>) -> TNode<Object> = Self::call_runtime_with_3_args_2::<String, Smi, Smi>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as CallRuntime<String, String, String, TNode<String>, TNode<String>, TNode<String>>: call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<String>, args_2: TNode<String>, args_3: TNode<String>) -> TNode<Object> = Self::call_runtime_with_3_args_2::<String, String, String>);

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy> TailCallRuntime<Object, T, U, TNode<Object>, TNode<T>, TNode<U>> for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T> + New<TNode<U>, U>,
{
    #[inline(always)]
    unsafe fn tail_call_runtime(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<Object>,
        args_2: TNode<T>,
        args_3: TNode<U>,
    ) {
        CodeAssembler::tail_call_runtime_t_node_object::<T, U>(self, function, context, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<Smi, Name, HeapObject, TNode<Smi>, TNode<Name>, TNode<HeapObject>>: tail_call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<Smi>, args_2: TNode<Name>, args_3: TNode<HeapObject>) = Self::tail_call_runtime_with_3_args_2::<Smi, Name, HeapObject>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<JSAny, TaggedIndex, FeedbackVector, TNode<JSAny>, TNode<TaggedIndex>, TNode<FeedbackVector>>: tail_call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<TaggedIndex>, args_3: TNode<FeedbackVector>) = Self::tail_call_runtime_with_3_args_2::<JSAny, TaggedIndex, FeedbackVector>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<JSAny, Name, Object, TNode<JSAny>, TNode<Name>, TNode<Object>>: tail_call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<Name>, args_3: TNode<Object>) = Self::tail_call_runtime_object_function_id_js_any::<Name>);
#[cfg(feature = "builtins")]
rt::forward!(CodeAssembler as TailCallRuntime<JSAny, JSAny, Object, TNode<JSAny>, TNode<JSAny>, TNode<Object>>: tail_call_runtime(&self, function: FunctionId, context: TNode<Object>, args: TNode<JSAny>, args_2: TNode<JSAny>, args_3: TNode<Object>) = Self::tail_call_runtime_object_function_id_js_any::<JSAny>);

#[cfg(feature = "builtins")]
impl<T: Copy> TailCallRuntime<JSAny, Object, T, TNode<JSAny>, TNode<Object>, TNode<T>> for CodeAssembler
where
    TNode<Object>: New<TNode<T>, T>,
{
    #[inline(always)]
    unsafe fn tail_call_runtime(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: TNode<JSAny>,
        args_2: TNode<Object>,
        args_3: TNode<T>,
    ) {
        CodeAssembler::tail_call_runtime_t_node_js_any::<T>(self, function, context, args, args_2, args_3)
    }
}

/// TODO(solanes, v8:6949): this class should be merged into
/// TypedCodeAssemblerVariable. It's required to be separate for
/// CodeAssemblerVariableLists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariable {
    pub impl_: Ptr<CodeAssemblerVariableImpl>,
    pub state: Ptr<CodeAssemblerState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplComparator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedCodeAssemblerVariable<T> {
    pub base: CodeAssemblerVariable,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] TypedCodeAssemblerVariable<T>, base: CodeAssemblerVariable);

impl<T: Copy> TypedCodeAssemblerVariable<T> {
    #[inline]
    pub unsafe fn destroy(&self) { CodeAssemblerVariable::destroy(self); }

    #[inline]
    pub unsafe fn construct_with_initial_value<const N: u8>(
        &self,
        initial_value: TNode<T>,
        assembler: Ptr<CodeAssembler>,
    ) {
        CodeAssemblerVariable::construct_with_initial_value(
            self,
            assembler,
            MachineRepresentation::from_raw(N),
            initial_value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn construct<const N: u8>(&self, assembler: Ptr<CodeAssembler>) {
        CodeAssemblerVariable::construct(self, assembler, MachineRepresentation::from_raw(N));
    }

    #[inline]
    pub unsafe fn value(&self) -> TNode<T> { TNode::unchecked_cast(CodeAssemblerVariable::value(self)) }

    #[inline]
    pub unsafe fn assign(&self, value: TNode<T>) { self.bind(value.to_node_ptr()); }
}

impl<T: Copy> rt::Destroy for TypedCodeAssemblerVariable<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedCodeAssemblerVariable<T>) { TypedCodeAssemblerVariable::<T>::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerLabel {
    pub bound: bool,
    pub merge_count: usize,
    pub state: Ptr<CodeAssemblerState>,
    pub label: Ptr<RawMachineLabel>,
    /// Map of variables that need to be merged to their phi nodes (or placeholders
    /// for those phis).
    pub variable_phis: MapNodeCodeAssemblerVariableImpl,
    /// Map of variables to the list of value nodes that have been added from each
    /// merge path in their order of merging.
    pub variable_merges: MapNodeVector,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeAssemblerLabelType {
    Deferred,
    NonDeferred,
}

impl CodeAssemblerLabel {
    #[inline]
    pub unsafe fn construct(&self, assembler: Ptr<CodeAssembler>, type_: CodeAssemblerLabelType) {
        self.construct_with_vars_count(assembler, 0, Ptr::null(), type_);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_with_merged_variables(
        &self,
        assembler: Ptr<CodeAssembler>,
        merged_variables: Ptr<CodeAssemblerVariableList>,
        type_: CodeAssemblerLabelType,
    ) {
        self.construct_with_vars_count(assembler, merged_variables.size(), merged_variables.index(0), type_);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_with_vars(
        &self,
        assembler: Ptr<CodeAssembler>,
        vars: initializer_list<Ptr<CodeAssemblerVariable>>,
        type_: CodeAssemblerLabelType,
    ) {
        self.construct_with_vars_count(assembler, vars.size(), vars.begin(), type_);
    }

    #[inline]
    pub unsafe fn construct_with_merged_variable(
        &self,
        assembler: Ptr<CodeAssembler>,
        mut merged_variable: Ptr<CodeAssemblerVariable>,
        type_: CodeAssemblerLabelType,
    ) {
        self.construct_with_vars_count(assembler, 1, merged_variable.p(), type_);
    }

    #[inline]
    pub unsafe fn is_bound(&self) -> bool { self.bound }

    #[inline]
    pub unsafe fn is_used(&self) -> bool { self.merge_count != 0 }
}

impl rt::Destroy for CodeAssemblerLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssemblerLabel) { CodeAssemblerLabel::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerParameterizedLabelBase {
    pub state: Ptr<CodeAssemblerState>,
    pub phi_inputs: VectorNodeVector,
    pub phi_nodes: vector<Ptr<Node>, allocator<Ptr<Node>>>,
    pub plain_label: CodeAssemblerLabel,
}

impl CodeAssemblerParameterizedLabelBase {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.plain_label.destroy();
        self.phi_nodes.destroy();
        self.phi_inputs.destroy_2();
    }

    #[inline]
    pub unsafe fn is_used(&self) -> bool { self.plain_label.is_used() }

    #[inline]
    pub unsafe fn construct(&self, assembler: Ptr<CodeAssembler>, arity: usize, type_: CodeAssemblerLabelType) {
        self.m().state = assembler.state();
        self.m().phi_inputs = VectorNodeVector::with_n(arity);
        self.m().phi_nodes = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new();
        self.plain_label.construct(assembler, type_);
    }

    #[inline]
    pub unsafe fn plain_label(&self) -> Ptr<CodeAssemblerLabel> { self.plain_label.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerExceptionHandlerLabel {
    pub base: CodeAssemblerParameterizedLabelBase,
}

rt::derives!(CodeAssemblerExceptionHandlerLabel, base: CodeAssemblerParameterizedLabelBase);

impl CodeAssemblerExceptionHandlerLabel {
    #[inline]
    pub unsafe fn destroy(&self) { CodeAssemblerParameterizedLabelBase::destroy(self); }

    pub const ARITY: usize = 1;

    #[inline]
    pub unsafe fn construct(&self, assembler: Ptr<CodeAssembler>, type_: CodeAssemblerLabelType) {
        CodeAssemblerParameterizedLabelBase::construct(self, assembler, Self::ARITY, type_);
    }

    #[inline]
    pub unsafe fn add_inputs(&self, inputs: TNode<JSAny>) {
        CodeAssemblerParameterizedLabelBase::add_inputs(
            self,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[inputs.to_node_ptr()]))).0),
        );
    }

    #[inline]
    pub unsafe fn create_phis(&self, results: Ptr<TNode<JSAny>>) {
        let phi_nodes = CodeAssemblerParameterizedLabelBase::create_phis(
            self,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
                ])))
                .0,
            ),
        );
        let it = phi_nodes.begin();
        Self::assign_phi(results, *it.post_inc(0).deref());
    }

    #[inline]
    pub unsafe fn assign_phi(result: Ptr<TNode<JSAny>>, phi: Ptr<Node>) {
        if !phi.is_null() {
            *result.m() = TNode::unchecked_cast(phi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerState {
    pub raw_assembler: unique_ptr<RawMachineAssembler, default_delete<RawMachineAssembler>>,
    pub kind: CodeKind,
    pub name: Ptr<i8>,
    pub builtin: Builtin,
    pub code_generated: bool,
    pub variables: ZoneSetCodeAssemblerVariableImpl,
    pub call_prologue: function_6,
    pub call_epilogue: function_6,
    pub exception_handler_labels:
        vector<Ptr<CodeAssemblerExceptionHandlerLabel>, allocator<Ptr<CodeAssemblerExceptionHandlerLabel>>>,
    pub next_variable_id: u32,
    pub jsgraph: Ptr<JSGraph>,
    /// Only used by CodeStubAssembler builtins.
    pub macro_call_stack: VectorStrPairI32,
}

impl CodeAssemblerState {
    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn next_variable_id(&self) -> u32 {
        let v = self.next_variable_id;
        self.m().next_variable_id = v.wrapping_add(1);
        v
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedExceptionHandler {
    pub has_handler: bool,
    pub assembler: Ptr<CodeAssembler>,
    pub compatibility_label: Ptr<CodeAssemblerLabel>,
    pub label: unique_ptr<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>,
    pub exception: Ptr<TypedCodeAssemblerVariable<Object>>,
}

impl rt::Destroy for ScopedExceptionHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedExceptionHandler) { ScopedExceptionHandler::destroy(&*this) }
}

impl CodeAssemblerState {
    /// Create with call_stub linkage.
    /// |result_size| specifies the number of results returned by the stub.
    /// TODO(rmcilroy): move result_size to the CallInterfaceDescriptor.
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        descriptor: Ptr<CallInterfaceDescriptor>,
        kind: CodeKind,
        name: Ptr<i8>,
        builtin: Builtin,
    ) {
        self.construct_with_call_descriptor(
            isolate,
            zone,
            Linkage::get_stub_call_descriptor(
                zone,
                descriptor,
                descriptor.get_stack_parameter_count(),
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            ),
            kind,
            name,
            builtin,
        );
    }

    pub unsafe fn construct_with_call_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        call_descriptor: Ptr<CallDescriptor>,
        kind: CodeKind,
        name: Ptr<i8>,
        builtin: Builtin,
    ) {
        let p = rt::operator_new(size_of::<RawMachineAssembler>()).cast::<RawMachineAssembler>();
        p.construct(
            isolate,
            zone.make_tf_graph(zone),
            call_descriptor,
            MachineType::PointerRepresentation(),
            InstructionSelector::supported_machine_operator_flags(),
            InstructionSelector::alignment_requirements(),
        );
        self.m().raw_assembler = unique_ptr::<RawMachineAssembler, default_delete<RawMachineAssembler>>::with_ptr(p);
        self.m().kind = kind;
        self.m().name = name;
        self.m().builtin = builtin;
        self.m().code_generated = false;
        self.variables.construct(zone);
        self.m().call_prologue = function_6::new();
        self.m().call_epilogue = function_6::new();
        self.m().exception_handler_labels =
            vector::<Ptr<CodeAssemblerExceptionHandlerLabel>, allocator<Ptr<CodeAssemblerExceptionHandlerLabel>>>::new(
            );
        self.m().next_variable_id = 0;
        self.m().jsgraph = zone.make_js_graph(
            isolate,
            self.raw_assembler.graph(),
            self.raw_assembler.common(),
            zone.make_js_operator_builder(zone),
            self.raw_assembler.simplified(),
            self.raw_assembler.machine(),
        );
        self.m().macro_call_stack = VectorStrPairI32::new();
    }

    pub unsafe fn destroy(&self) {
        self.macro_call_stack.destroy();
        self.exception_handler_labels.destroy();
        self.call_epilogue.destroy();
        self.call_prologue.destroy();
        self.variables.destroy();
        self.raw_assembler.destroy_2();
    }

    pub unsafe fn parameter_count(&self) -> i32 { self.raw_assembler.parameter_count() as i32 }
}

impl CodeAssembler {
    pub unsafe fn destroy(&self) {}
}

impl CodeAssemblerState {
    pub unsafe fn inside_block(&self) -> bool { self.raw_assembler.inside_block() }

    pub unsafe fn set_initial_debug_information(&self, msg: Ptr<i8>, file: Ptr<i8>, line: i32) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakOnNodeDecorator {
    pub base: GraphDecorator,
    pub node_id: u32,
}

rt::derives!(BreakOnNodeDecorator, base: GraphDecorator);

impl BreakOnNodeDecorator {
    #[inline]
    pub unsafe fn destroy(&self) { GraphDecorator::destroy(self); }

    #[inline]
    pub unsafe fn new(node_id: u32) -> Self {
        let mut this = Self { base: GraphDecorator::new(), node_id };
        this.vptr = Ptr::new(rt::table!(BREAK_ON_NODE_DECORATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        if node.id() == self.node_id {
            OS::debug_break();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakOnNodeDecoratorVtable {
    pub destroy: unsafe fn(*mut BreakOnNodeDecorator),
    pub delete: unsafe fn(*mut BreakOnNodeDecorator),
    pub decorate: unsafe fn(*mut BreakOnNodeDecorator, *mut Node),
}

pub static BREAK_ON_NODE_DECORATOR_VTABLE: rt::Const<(rt::VTable<BreakOnNodeDecoratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BreakOnNodeDecoratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BreakOnNodeDecorator>());
            },
            decorate: |p0, p1| unsafe { (*p0).decorate(Ptr::new(p1)) },
        },
    },));

impl CodeAssembler {
    pub unsafe fn break_on_node(&self, node_id: i32) {
        let graph = self.raw_assembler().graph();
        let zone = graph.zone();
        let decorator = zone.make(BreakOnNodeDecorator::new(node_id as u32)).cast::<GraphDecorator>();
        graph.add_decorator(decorator);
    }

    pub unsafe fn register_call_generation_callbacks(
        &self,
        call_prologue: Ptr<function_6>,
        call_epilogue: Ptr<function_6>,
    ) {
        // The callback can be registered only once.
        rt::dcheck!(!self.state.call_prologue.to_bool());
        rt::dcheck!(!self.state.call_epilogue.to_bool());
        self.state.call_prologue.assign(call_prologue);
        self.state.call_epilogue.assign(call_epilogue);
    }

    pub unsafe fn unregister_call_generation_callbacks(&self) {
        self.state.call_prologue.assign_ptrrtcvoid(Ptr::null());
        self.state.call_epilogue.assign_ptrrtcvoid(Ptr::null());
    }

    /// Calls respective callback registered in the state.
    pub unsafe fn call_prologue(&self) {
        if self.state.call_prologue.to_bool() {
            self.state.call_prologue.call();
        }
    }

    pub unsafe fn call_epilogue(&self) {
        if self.state.call_epilogue.to_bool() {
            self.state.call_epilogue.call();
        }
    }

    pub unsafe fn word32_shift_is_safe(&self) -> bool { self.raw_assembler().machine().word32_shift_is_safe() }
}

impl BuiltinCompilationScheduler {
    pub unsafe fn destroy(&self) {
        // Did you forget to call await_and_finalize_current_batch()?
        check_eq_2!(0, self.current_batch_zone_size, c"0 == current_batch_zone_size_");
        check!(self.main_thread_output_queue.empty(), c"main_thread_output_queue_.empty()");
        self.main_thread_output_queue.destroy_2::<64, 64>();
    }

    pub unsafe fn compile_code(
        &self,
        isolate: Ptr<Isolate>,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(job.p());
        let input_zone_batch_size: usize = 1536 * MB as usize;
        // This must be called from the main thread.
        rt::dcheck!(ThreadId::current().eq(isolate.thread_id()));
        // DCHECK(job->compilation_info()->code_kind() == CodeKind::BUILTIN || job->compilation_info()->code_kind() ==
        //     CodeKind::BYTECODE_HANDLER);
        let _cmp = matches!(job.prepare_job(isolate), CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->PrepareJob(isolate)");
        if self.current_batch_zone_size >= input_zone_batch_size {
            self.await_and_finalize_current_batch(isolate);
        }
        self.queue_job(isolate, unique_ptr::new_move(job.p()));
    }

    pub unsafe fn queue_job(
        &self,
        isolate: Ptr<Isolate>,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(job.p());
        let v = job.compilation_info().zone().allocation_size();
        self.m().current_batch_zone_size = self.current_batch_zone_size.wrapping_add(v);
        if V8_FLAGS.concurrent_builtin_generation.to_value() {
            let dispatcher = isolate.optimizing_compile_dispatcher();
            // Spin until we can queue the job.
            while !dispatcher.try_queue_for_optimization(job.p()) {
                yield_();
            }
        } else {
            let _cmp = matches!(
                job.execute_job(isolate.counters().runtime_call_stats(), isolate.main_thread_local_isolate()),
                CompilationJobStatus::SUCCEEDED
            );
            rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->ExecuteJob(isolate->counters()->runtime_call_stats(), isolate->main_thread_local_isolate())");
            if !V8_FLAGS.turbo_profiling.to_value() {
                self.main_thread_output_queue.push_back::<64>(job.p());
            } else {
                // When profiling builtins for PGO, each builtin must be completely
                // generated one at a time (i.e. prepare_job, execute_job, and finalize_job)
                // instead of batched.
                self.finalize_job_on_main_thread(isolate, job.get());
            }
        }
    }

    pub unsafe fn finalize_job_on_main_thread(&self, isolate: Ptr<Isolate>, job: Ptr<TurbofanCompilationJob>) {
        let _cmp = matches!(job.finalize_job(isolate), CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->FinalizeJob(isolate)");
        self.m().builtins_installed_count = self.builtins_installed_count.wrapping_add(1);
    }

    pub unsafe fn await_and_finalize_current_batch(&self, isolate: Ptr<Isolate>) {
        if V8_FLAGS.concurrent_builtin_generation.to_value() {
            let dispatcher = isolate.optimizing_compile_dispatcher();
            dispatcher.wait_until_compilation_jobs_done();
            self.m().builtins_installed_count = dispatcher.install_generated_builtins(self.builtins_installed_count);
        } else {
            // DCHECK_IMPLIES(v8_flags.turbo_profiling, main_thread_output_queue.empty());
            while !self.main_thread_output_queue.empty() {
                self.finalize_job_on_main_thread(isolate, self.main_thread_output_queue.front::<64>().get());
                self.main_thread_output_queue.pop_front::<64>();
            }
        }
        self.m().current_batch_zone_size = 0;
    }
}

impl CodeAssembler {
    pub unsafe fn is64(&self) -> bool { self.raw_assembler().machine().is64() }

    pub unsafe fn is32(&self) -> bool { self.raw_assembler().machine().is32() }

    pub unsafe fn is_float64_round_up_supported(&self) -> bool {
        self.raw_assembler().machine().float64_round_up().is_supported()
    }

    pub unsafe fn is_float64_round_down_supported(&self) -> bool {
        self.raw_assembler().machine().float64_round_down().is_supported()
    }

    pub unsafe fn is_float64_round_ties_even_supported(&self) -> bool {
        self.raw_assembler().machine().float64_round_ties_even().is_supported()
    }

    pub unsafe fn is_float64_round_truncate_supported(&self) -> bool {
        self.raw_assembler().machine().float64_round_truncate().is_supported()
    }

    pub unsafe fn is_truncate_float64_to_float16_raw_bits_supported(&self) -> bool {
        self.raw_assembler().machine().truncate_float64_to_float16_raw_bits().is_supported()
    }

    pub unsafe fn is_change_float16_raw_bits_to_float64_supported(&self) -> bool {
        self.raw_assembler().machine().change_float16_raw_bits_to_float64().is_supported()
    }

    pub unsafe fn is_int32_abs_with_overflow_supported(&self) -> bool {
        self.raw_assembler().machine().int32_abs_with_overflow().is_supported()
    }

    pub unsafe fn is_int64_abs_with_overflow_supported(&self) -> bool {
        self.raw_assembler().machine().int64_abs_with_overflow().is_supported()
    }

    pub unsafe fn is_int_ptr_abs_with_overflow_supported(&self) -> bool {
        if self.is64() {
            self.is_int64_abs_with_overflow_supported()
        } else {
            self.is_int32_abs_with_overflow_supported()
        }
    }

    pub unsafe fn is_word32_popcnt_supported(&self) -> bool {
        self.raw_assembler().machine().word32_popcnt().is_supported()
    }

    pub unsafe fn is_word64_popcnt_supported(&self) -> bool {
        self.raw_assembler().machine().word64_popcnt().is_supported()
    }

    pub unsafe fn is_word32_ctz_supported(&self) -> bool { self.raw_assembler().machine().word32_ctz().is_supported() }

    pub unsafe fn is_word64_ctz_supported(&self) -> bool { self.raw_assembler().machine().word64_ctz().is_supported() }

    /// Constants.
    pub unsafe fn unique_int32_constant(&self, value: i32) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.jsgraph().unique_int32_constant(value))
    }

    pub unsafe fn int32_constant(&self, value: i32) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.jsgraph().int32_constant(value))
    }

    pub unsafe fn unique_int64_constant(&self, value: isize) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.jsgraph().unique_int64_constant(value))
    }

    pub unsafe fn int64_constant(&self, value: isize) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.jsgraph().int64_constant(value))
    }

    pub unsafe fn unique_int_ptr_constant(&self, value: isize) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.jsgraph().unique_int_ptr_constant(value))
    }

    pub unsafe fn int_ptr_constant(&self, value: isize) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.jsgraph().int_ptr_constant(value))
    }

    // DCHECK(TaggedIndex::is_valid(value));
    pub unsafe fn tagged_index_constant(&self, value: isize) -> TNode<TaggedIndex> {
        self.unchecked_cast::<TaggedIndex>(self.jsgraph().tagged_index_constant(value))
    }

    pub unsafe fn number_constant(&self, value: f64) -> TNode<Number> {
        let mut smi_value: i32 = 0;
        if double_to_smi_integer(value, smi_value.p()) {
            self.unchecked_cast_t_node::<Number, _>(self.smi_constant_i32(smi_value))
        } else {
            // We allocate the heap number constant eagerly at this point instead of
            // deferring allocation to code generation
            // (see allocate_and_install_requested_heap_numbers) since that makes it easier
            // to generate constant lookups for embedded builtins.
            self.unchecked_cast_t_node::<Number, HeapNumber>(
                self.heap_constant_no_hole(self.isolate().factory().new_heap_number_for_code_assembler(value)),
            )
        }
    }

    pub unsafe fn smi_constant_smi(&self, value: TaggedSmi) -> TNode<Smi> {
        self.unchecked_cast_t_node::<Smi, _>(
            self.bitcast_word_to_tagged_signed(TNode::from_t_node_int_ptr_t(
                self.int_ptr_constant(value.ptr() as isize),
            )),
        )
    }

    pub unsafe fn smi_constant_i32(&self, value: i32) -> TNode<Smi> { self.smi_constant_smi(Smi::from_int(value)) }

    pub unsafe fn canonicalize_embedded_builtins_constant_if_needed(&self, object: Handle_2<HeapObject>) {
        // This must be called on the main thread so that the builtins constant
        // indices are reproducible from run to run of mksnapshot.
        rt::dcheck!(ThreadId::current().eq(self.isolate().thread_id()));
        let mut dummy_root = RootIndex::UndefinedValue;
        let mut dummy_builtin: Builtin = 0;
        if self.isolate().is_generating_embedded_builtins()
            && !self.isolate().roots_table().is_root_handle(object, dummy_root.p())
            && !self.isolate().builtins().IsBuiltinHandle(object, dummy_builtin.p())
            && !is_instruction_stream(object.deref_heap_object())
        {
            self.isolate().builtins_constants_table_builder().add_object(Handle::from_handle(object));
        }
    }

    /// This emits an untyped heap constant that is never a hole.
    pub unsafe fn untyped_heap_constant_no_hole(&self, object: Handle_2<HeapObject>) -> TNode<HeapObject> {
        // jsgraph()->heap_constant_no_hole does a CHECK that it is in fact a hole
        // value.
        self.canonicalize_embedded_builtins_constant_if_needed(object);
        self.unchecked_cast::<HeapObject>(self.jsgraph().heap_constant_no_hole(object))
    }

    /// This is used to emit untyped heap constants that can be a hole value.
    /// Only use this if you really need to and cannot use *NoHole or *Hole.
    pub unsafe fn untyped_heap_constant_maybe_hole(&self, object: Handle_2<HeapObject>) -> TNode<HeapObject> {
        self.canonicalize_embedded_builtins_constant_if_needed(object);
        self.unchecked_cast::<HeapObject>(self.jsgraph().heap_constant_maybe_hole(object))
    }

    /// This is used to emit an untyped heap constant that can only be Hole values.
    pub unsafe fn untyped_heap_constant_hole(&self, object: Handle_2<HeapObject>) -> TNode<HeapObject> {
        self.canonicalize_embedded_builtins_constant_if_needed(object);
        self.unchecked_cast::<HeapObject>(self.jsgraph().heap_constant_hole(object))
    }

    pub unsafe fn string_constant(&self, str_: Ptr<i8>) -> TNode<String> {
        let internalized_string = Handle_2::<String>::from_handle(FactoryBase::<Factory>::internalize_string(
            &*self.factory(),
            string_view::from_value(str_),
        ));
        self.canonicalize_embedded_builtins_constant_if_needed(Handle_2::from_handle(internalized_string));
        self.unchecked_cast_t_node::<String, String>(self.heap_constant_no_hole(internalized_string))
    }

    pub unsafe fn boolean_constant(&self, value: bool) -> TNode<Boolean> {
        let object = self.isolate().factory().to_boolean(value);
        self.unchecked_cast::<Boolean>(
            self.jsgraph().heap_constant_no_hole(casting::cast::<HeapObject, Boolean, _, _>(object)),
        )
    }

    pub unsafe fn external_constant(&self, address: ExternalReference) -> TNode<ExternalReference> {
        self.unchecked_cast::<ExternalReference>(self.raw_assembler().external_constant(address))
    }

    pub unsafe fn isolate_field(&self, id: IsolateFieldId) -> TNode<ExternalReference> {
        self.external_constant(ExternalReference::create(id))
    }

    pub unsafe fn float32_constant(&self, value: f64) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.jsgraph().float32_constant(value as f32))
    }

    pub unsafe fn float64_constant(&self, value: f64) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.jsgraph().float64_constant(value))
    }

    pub unsafe fn float64_constant_float64(&self, value: Float64) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.jsgraph().float64_constant_float64(value))
    }

    pub unsafe fn is_map_offset_constant(&self, node: Ptr<Node>) -> bool {
        self.raw_assembler().is_map_offset_constant(node)
    }

    pub unsafe fn try_to_int32_constant(&self, node: TNode<IntegralT>, out_value: Ptr<i32>) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m)
            && m.is_in_range(Ptr::to(&mut (i32::MIN as isize)), Ptr::to(&mut (i32::MAX as isize)))
        {
            *out_value.m() = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) as i32;
            return true;
        }
        let m = Int32Matcher::new(node.to_node_ptr());
        if m.base.has_resolved_value_2() {
            *out_value.m() = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m);
            return true;
        }
        false
    }

    pub unsafe fn try_to_int64_constant(&self, node: TNode<IntegralT>, out_value: Ptr<isize>) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            *out_value.m() = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m);
        }
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m)
    }

    pub unsafe fn try_to_smi_constant(&self, tnode: TNode<Smi>, out_value: Ptr<TaggedSmi>) -> bool {
        let mut node = tnode.to_node_ptr();
        if matches!(node.opcode(), IrOpcodeValue::BitcastWordToTaggedSigned) {
            node = node.input_at(0);
        }
        self.try_to_smi_constant_integral_t(
            TNode::from_t_node_int_ptr_t(self.reinterpret_cast::<IntPtrT>(tnode.to_node_ptr())),
            out_value,
        )
    }

    pub unsafe fn try_to_smi_constant_integral_t(&self, node: TNode<IntegralT>, out_value: Ptr<TaggedSmi>) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            let value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m);
            // Make sure that the value is actually a smi
            check_eq!(
                0,
                value & ((1 << SMI_SHIFT_SIZE) - 1),
                c"0 == value & ((static_cast<intptr_t>(1) << kSmiShiftSize) - 1)"
            );
            *out_value.m() = TaggedSmi::with_ptr(value as usize);
            return true;
        }
        false
    }

    pub unsafe fn try_to_int_ptr_constant(&self, tnode: TNode<Smi>, out_value: Ptr<isize>) -> bool {
        let mut node = tnode.to_node_ptr();
        if matches!(node.opcode(), IrOpcodeValue::BitcastWordToTaggedSigned)
            || matches!(node.opcode(), IrOpcodeValue::BitcastWordToTagged)
        {
            node = node.input_at(0);
        }
        self.try_to_int_ptr_constant_integral_t(
            TNode::from_t_node_int_ptr_t(self.reinterpret_cast::<IntPtrT>(tnode.to_node_ptr())),
            out_value,
        )
    }

    pub unsafe fn try_to_int_ptr_constant_integral_t(&self, node: TNode<IntegralT>, out_value: Ptr<isize>) -> bool {
        let m = Int64Matcher::new(node.to_node_ptr());
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            *out_value.m() = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m);
        }
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m)
    }

    pub unsafe fn is_undefined_constant(&self, node: TNode<Object>) -> bool {
        let m = HeapObjectMatcher::new(node.to_node_ptr());
        m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.isolate().factory().undefined_value())))
    }

    pub unsafe fn is_null_constant(&self, node: TNode<Object>) -> bool {
        let m = HeapObjectMatcher::new(node.to_node_ptr());
        m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.isolate().factory().null_value())))
    }

    pub unsafe fn untyped_parameter(&self, index: i32) -> Ptr<Node> {
        if index == Self::TARGET_PARAMETER_INDEX {
            return self.raw_assembler().target_parameter();
        }
        self.raw_assembler().parameter(index as usize)
    }

    pub unsafe fn is_js_function_call(&self) -> bool {
        let call_descriptor = self.raw_assembler().call_descriptor();
        call_descriptor.is_js_function_call()
    }

    pub unsafe fn get_js_context_parameter(&self) -> TNode<Context> {
        let call_descriptor = self.raw_assembler().call_descriptor();
        rt::dcheck!(call_descriptor.is_js_function_call());
        self.parameter::<Context>(
            Linkage::get_js_call_context_param_index(call_descriptor.js_parameter_count() as i32),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p() }),
        )
    }

    pub unsafe fn get_js_dispatch_handle_parameter(&self) -> TNode<JSDispatchHandleT> {
        let call_descriptor = self.raw_assembler().call_descriptor();
        rt::dcheck!(call_descriptor.is_js_function_call());
        // In JS call descriptors, implicit register parameters (new.target, argc,
        // dispatch_handle, context) are indexed immediately after the formal JS stack
        // parameters (0 .. JSParameterCount() - 1).
        self.unchecked_parameter::<JSDispatchHandleT>(Linkage::get_js_call_dispatch_handle_param_index(
            call_descriptor.js_parameter_count() as i32,
        ))
    }

    pub unsafe fn is_at_start(&self) -> bool { self.raw_assembler().is_at_start() }

    /// Support for code with a "dynamic" parameter count.
    ///
    /// Code assembled by our code assembler always has a "static" parameter count
    /// as defined by the call descriptor for the code. This parameter count is
    /// known at compile time. However, some builtins also have a "dynamic"
    /// parameter count because they can be installed on different function
    /// objects with different parameter counts. In that case, the actual
    /// parameter count is only known at runtime. Examples of such builtins
    /// include the compile_lazy builtin and the InterpreterEntryTrampoline, or the
    /// generic JSToWasm wrappers. These builtins then may have to obtain the
    /// "dynamic" parameter count, for example to correctly remove all function
    /// arguments (including padding arguments) from the stack.
    pub unsafe fn has_dynamic_js_parameter_count(&self) -> bool {
        !self.raw_assembler().dynamic_js_parameter_count().is_null()
    }

    // DCHECK(has_dynamic_js_parameter_count());
    pub unsafe fn dynamic_js_parameter_count(&self) -> TNode<Uint16T> {
        self.unchecked_cast::<Uint16T>(self.raw_assembler().dynamic_js_parameter_count())
    }

    pub unsafe fn set_dynamic_js_parameter_count(&self, parameter_count: TNode<Uint16T>) {
        rt::dcheck!(!self.has_dynamic_js_parameter_count());
        rt::dcheck!(self.is_js_function_call());
        // For code to support a dynamic parameter count, its static parameter count
        // must currently be zero (kDontAdaptArgumentsSentinel), i.e. varargs.
        // Otherwise we'd also need to ensure that the dynamic parameter count is not
        // smaller than the static one.
        rt::dcheck!(self.raw_assembler().call_descriptor().js_parameter_count() == 0);
        rt::dcheck!(self.raw_assembler().call_descriptor().parameter_slot_count() == 0);
        self.raw_assembler().set_dynamic_js_parameter_count(parameter_count.to_node_ptr());
    }

    pub unsafe fn return_(&self, value: TNode<Object>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(0).IsTagged());
        self.raw_assembler().return_(value.to_node_ptr());
    }

    pub unsafe fn return_with_value2(&self, value1: TNode<Object>, value2: TNode<Object>) {
        rt::dcheck!(2 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(0).IsTagged());
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(1).IsTagged());
        self.raw_assembler().return_with_v2(value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_with_value2_and_value3(
        &self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        value3: TNode<Object>,
    ) {
        rt::dcheck!(3 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(0).IsTagged());
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(1).IsTagged());
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(2).IsTagged());
        self.raw_assembler().return_with_v2_and_v3(value1.to_node_ptr(), value2.to_node_ptr(), value3.to_node_ptr());
    }

    pub unsafe fn return_int32_t(&self, value: TNode<Int32T>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(MachineType::Int32().eq(self.raw_assembler().call_descriptor().get_return_type(0)));
        self.raw_assembler().return_(value.to_node_ptr());
    }

    pub unsafe fn return_uint32_t(&self, value: TNode<Uint32T>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(MachineType::Uint32().eq(self.raw_assembler().call_descriptor().get_return_type(0)));
        self.raw_assembler().return_(value.to_node_ptr());
    }

    pub unsafe fn return_word_t(&self, value: TNode<WordT>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(
            MachineType::PointerRepresentation()
                == self.raw_assembler().call_descriptor().get_return_type(0).representation()
        );
        self.raw_assembler().return_(value.to_node_ptr());
    }

    pub unsafe fn return_float32_t(&self, value: TNode<Float32T>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(MachineType::Float32().eq(self.raw_assembler().call_descriptor().get_return_type(0)));
        self.raw_assembler().return_(value.to_node_ptr());
    }

    pub unsafe fn return_float64_t(&self, value: TNode<Float64T>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(MachineType::Float64().eq(self.raw_assembler().call_descriptor().get_return_type(0)));
        self.raw_assembler().return_(value.to_node_ptr());
    }

    pub unsafe fn return_word_t_with_value2(&self, value1: TNode<WordT>, value2: TNode<WordT>) {
        rt::dcheck!(2 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(
            MachineType::PointerRepresentation()
                == self.raw_assembler().call_descriptor().get_return_type(0).representation()
        );
        rt::dcheck!(
            MachineType::PointerRepresentation()
                == self.raw_assembler().call_descriptor().get_return_type(1).representation()
        );
        self.raw_assembler().return_with_v2(value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_word32_t(&self, value1: TNode<Word32T>, value2: TNode<Word32T>) {
        rt::dcheck!(2 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(matches!(
            self.raw_assembler().call_descriptor().get_return_type(0).representation(),
            MachineRepresentation::Word32
        ));
        rt::dcheck!(matches!(
            self.raw_assembler().call_descriptor().get_return_type(1).representation(),
            MachineRepresentation::Word32
        ));
        self.raw_assembler().return_with_v2(value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_word_t_with_value2_object(&self, value1: TNode<WordT>, value2: TNode<Object>) {
        rt::dcheck!(2 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(
            MachineType::PointerRepresentation()
                == self.raw_assembler().call_descriptor().get_return_type(0).representation()
        );
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(1).IsTagged());
        self.raw_assembler().return_with_v2(value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn return_word32_t_object(&self, value1: TNode<Word32T>, value2: TNode<Object>) {
        rt::dcheck!(2 == self.raw_assembler().call_descriptor().return_count());
        rt::dcheck!(matches!(
            self.raw_assembler().call_descriptor().get_return_type(0).representation(),
            MachineRepresentation::Word32
        ));
        rt::dcheck!(self.raw_assembler().call_descriptor().get_return_type(1).IsTagged());
        self.raw_assembler().return_with_v2(value1.to_node_ptr(), value2.to_node_ptr());
    }

    pub unsafe fn pop_and_return(&self, pop: Ptr<Node>, value: Ptr<Node>) {
        rt::dcheck!(1 == self.raw_assembler().call_descriptor().return_count());
        self.raw_assembler().pop_and_return(pop, value);
    }

    pub unsafe fn pop_and_return_with_value2(
        &self,
        pop: Ptr<Node>,
        value1: Ptr<Node>,
        value2: Ptr<Node>,
        value3: Ptr<Node>,
        value4: Ptr<Node>,
    ) {
        rt::dcheck!(4 == self.raw_assembler().call_descriptor().return_count());
        self.raw_assembler().pop_and_return_with_v2_and_v3_and_v4(pop, value1, value2, value3, value4);
    }

    pub unsafe fn return_if(&self, condition: TNode<BoolT>, value: TNode<Object>) {
        rt::object!(if_return = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(if_continue = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), if_return, if_continue, BranchHint::None);
        self.bind(if_return);
        self.return_(value);
        self.bind(if_continue);
    }

    pub unsafe fn abort_csa_dcheck(&self, message: Ptr<Node>) {
        if BuiltinLookup::is_wasm_builtin_id(self.builtin()) {
            // We switch to the central stack for abort_csa_dcheck because it requires a
            // large amount of stack space to push the stack trace.
            self.switch_to_the_central_stack_if_needed();
        }
        self.raw_assembler().abort_csa_dcheck(message);
    }

    pub unsafe fn debug_break(&self) { self.raw_assembler().debug_break(); }

    pub unsafe fn unreachable(&self) { self.raw_assembler().unreachable(); }

    pub unsafe fn emit_comment(&self, str_: Ptr<string>) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        self.raw_assembler().comment(str_);
    }

    pub unsafe fn static_assert(&self, value: TNode<BoolT>, source: Ptr<i8>) {
        self.raw_assembler().static_assert(value.to_node_ptr(), source);
    }

    /// The following methods refer to source positions in CSA or Torque code
    /// compiled during mksnapshot, not JS compiled at runtime.
    pub unsafe fn set_source_position(&self, file: Ptr<i8>, line: i32) {
        self.raw_assembler().set_current_external_source_position(pair::with_u1(file, line));
    }

    pub unsafe fn push_source_position(&self) {
        let position = self.raw_assembler().get_current_external_source_position();
        self.state.macro_call_stack.push_back_copy(position);
    }

    pub unsafe fn pop_source_position(&self) { self.state.macro_call_stack.pop_back(); }

    pub unsafe fn get_macro_source_position_stack(&self) -> Ptr<VectorStrPairI32> { self.state.macro_call_stack.p() }

    pub unsafe fn bind(&self, label: Ptr<CodeAssemblerLabel>) { label.bind(); }

    /// Access to the frame pointer.
    pub unsafe fn load_frame_pointer(&self) -> TNode<RawPtrT> {
        self.unchecked_cast::<RawPtrT>(self.raw_assembler().load_frame_pointer())
    }

    pub unsafe fn load_parent_frame_pointer(&self) -> TNode<RawPtrT> {
        self.unchecked_cast::<RawPtrT>(self.raw_assembler().load_parent_frame_pointer())
    }

    /// Access to the stack pointer.
    pub unsafe fn load_stack_pointer(&self) -> TNode<RawPtrT> {
        self.unchecked_cast::<RawPtrT>(self.raw_assembler().load_stack_pointer())
    }

    pub unsafe fn set_stack_pointer(&self, ptr: TNode<RawPtrT>) {
        self.raw_assembler().set_stack_pointer(ptr.to_node_ptr());
    }

    pub unsafe fn load_tagged_from_root_register(&self, offset: TNode<IntPtrT>) -> TNode<Object> {
        self.bitcast_word_to_tagged(TNode::<WordT>::from_t_node_raw_ptr_t(self.load_pointer_from_root_register(offset)))
    }

    pub unsafe fn load_pointer_from_root_register(&self, offset: TNode<IntPtrT>) -> TNode<RawPtrT> {
        self.unchecked_cast::<RawPtrT>(self.load_machine_type_with_offset(
            MachineType::IntPtr(),
            self.raw_assembler().load_root_register(),
            offset.to_node_ptr(),
        ))
    }

    pub unsafe fn load_uint8_from_root_register(&self, offset: TNode<IntPtrT>) -> TNode<Uint8T> {
        self.unchecked_cast::<Uint8T>(self.load_machine_type_with_offset(
            MachineType::Uint8(),
            self.raw_assembler().load_root_register(),
            offset.to_node_ptr(),
        ))
    }

    pub unsafe fn stack_slot_ptr(&self, size: i32, alignment: i32) -> TNode<RawPtrT> {
        self.unchecked_cast::<RawPtrT>(self.raw_assembler().stack_slot_i32(size, alignment))
    }

    pub unsafe fn float32_add(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().float32_add(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float32_equal(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float32_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float32_greater_than(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float32_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float32_greater_than_or_equal(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(
            self.raw_assembler().float32_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float32_less_than(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float32_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float32_less_than_or_equal(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float32_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float32_mul(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().float32_mul(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float32_sub(&self, a: TNode<Float32T>, b: TNode<Float32T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().float32_sub(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_add(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_add(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_atan2(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_atan2(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_div(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_div(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_equal(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float64_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_greater_than(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float64_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_greater_than_or_equal(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(
            self.raw_assembler().float64_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_insert_high_word32(&self, a: TNode<Float64T>, b: TNode<Word32T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(
            self.raw_assembler().float64_insert_high_word32(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_insert_low_word32(&self, a: TNode<Float64T>, b: TNode<Word32T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(
            self.raw_assembler().float64_insert_low_word32(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn float64_less_than(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float64_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_less_than_or_equal(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float64_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_max(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_max(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_min(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_min(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_mod(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_mod(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_mul(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_mul(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_not_equal(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().float64_not_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_pow(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_pow(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn float64_sub(&self, a: TNode<Float64T>, b: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_sub(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn i8x16_eq(&self, a: TNode<I8x16T>, b: TNode<I8x16T>) -> TNode<I8x16T> {
        self.unchecked_cast::<I8x16T>(self.raw_assembler().i8x16_eq(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_add_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().int32_add(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_add_with_overflow(&self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<PairT<Int32T, BoolT>> {
        self.unchecked_cast::<PairT<Int32T, BoolT>>(
            self.raw_assembler().int32_add_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_div(&self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().int32_div(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_greater_than(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int32_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_greater_than_or_equal(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int32_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_less_than(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int32_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_less_than_or_equal(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int32_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_mod(&self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().int32_mod(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_mul_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().int32_mul(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_mul_with_overflow(&self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<PairT<Int32T, BoolT>> {
        self.unchecked_cast::<PairT<Int32T, BoolT>>(
            self.raw_assembler().int32_mul_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int32_sub_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().int32_sub(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int32_sub_with_overflow(&self, a: TNode<Int32T>, b: TNode<Int32T>) -> TNode<PairT<Int32T, BoolT>> {
        self.unchecked_cast::<PairT<Int32T, BoolT>>(
            self.raw_assembler().int32_sub_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int64_add(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().int64_add(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int64_div(&self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().int64_div(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int64_mod(&self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().int64_mod(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int64_mul_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().int64_mul(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int64_mul_high(&self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().int64_mul_high(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int64_sub_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().int64_sub(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int64_sub_with_overflow(&self, a: TNode<Int64T>, b: TNode<Int64T>) -> TNode<PairT<Int64T, BoolT>> {
        self.unchecked_cast::<PairT<Int64T, BoolT>>(
            self.raw_assembler().int64_sub_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_add_word_t(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().int_ptr_add(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_add_with_overflow(
        &self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode<PairT<IntPtrT, BoolT>> {
        self.unchecked_cast::<PairT<IntPtrT, BoolT>>(
            self.raw_assembler().int_ptr_add_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_div(&self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.raw_assembler().int_ptr_div(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_greater_than(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int_ptr_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_greater_than_or_equal(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(
            self.raw_assembler().int_ptr_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_less_than(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int_ptr_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_less_than_or_equal(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().int_ptr_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_mod(&self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.raw_assembler().int_ptr_mod(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_mul_word_t(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().int_ptr_mul(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_mul_high(&self, a: TNode<IntPtrT>, b: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.raw_assembler().int_ptr_mul_high(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_mul_with_overflow(
        &self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode<PairT<IntPtrT, BoolT>> {
        self.unchecked_cast::<PairT<IntPtrT, BoolT>>(
            self.raw_assembler().int_ptr_mul_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn int_ptr_sub_word_t(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().int_ptr_sub(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn int_ptr_sub_with_overflow(
        &self,
        a: TNode<IntPtrT>,
        b: TNode<IntPtrT>,
    ) -> TNode<PairT<IntPtrT, BoolT>> {
        self.unchecked_cast::<PairT<IntPtrT, BoolT>>(
            self.raw_assembler().int_ptr_sub_with_overflow(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_div(&self, a: TNode<Uint32T>, b: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().uint32_div(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint32_greater_than(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint32_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint32_greater_than_or_equal(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(
            self.raw_assembler().uint32_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint32_less_than(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint32_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint32_less_than_or_equal(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint32_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint32_mod(&self, a: TNode<Uint32T>, b: TNode<Uint32T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().uint32_mod(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint64_greater_than(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint64_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint64_greater_than_or_equal(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(
            self.raw_assembler().uint64_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint64_less_than(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint64_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint64_less_than_or_equal(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint64_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint64_mul_high(&self, a: TNode<Uint64T>, b: TNode<Uint64T>) -> TNode<Uint64T> {
        self.unchecked_cast::<Uint64T>(self.raw_assembler().uint64_mul_high(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint_ptr_greater_than(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint_ptr_greater_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint_ptr_greater_than_or_equal(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(
            self.raw_assembler().uint_ptr_greater_than_or_equal(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn uint_ptr_less_than(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint_ptr_less_than(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint_ptr_less_than_or_equal(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().uint_ptr_less_than_or_equal(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn uint_ptr_mul_high(&self, a: TNode<UintPtrT>, b: TNode<UintPtrT>) -> TNode<UintPtrT> {
        self.unchecked_cast::<UintPtrT>(self.raw_assembler().uint_ptr_mul_high(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_and_2_word32_ts(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_and(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_or_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_or(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_ror(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_ror(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_sar_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_sar(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_sar_shift_out_zeros(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(
            self.raw_assembler().word32_sar_shift_out_zeros(a.to_node_ptr(), b.to_node_ptr()),
        )
    }

    pub unsafe fn word32_shl_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_shl(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_shr_word32_t(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_shr(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word32_xor(&self, a: TNode<Word32T>, b: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_xor(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word64_and_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_and(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word64_or(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_or(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word64_sar_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_sar(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word64_shl_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_shl(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word64_shr_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_shr(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word64_xor_word64_t(&self, a: TNode<Word64T>, b: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_xor(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_and_word_t(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_and(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_or_word_t(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_or(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_ror(&self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_ror(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_sar_word_t(&self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_sar(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_sar_shift_out_zeros(&self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_sar_shift_out_zeros(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_shl_word_t(&self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_shl(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_shr_word_t(&self, a: TNode<WordT>, b: TNode<IntegralT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_shr(a.to_node_ptr(), b.to_node_ptr()))
    }

    pub unsafe fn word_xor(&self, a: TNode<WordT>, b: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_xor(a.to_node_ptr(), b.to_node_ptr()))
    }

    /// Pairwise operations for 32bit.
    pub unsafe fn int32_pair_add(
        &self,
        lhs_lo_word: TNode<Word32T>,
        lhs_hi_word: TNode<Word32T>,
        rhs_lo_word: TNode<Word32T>,
        rhs_hi_word: TNode<Word32T>,
    ) -> TNode<PairT<Word32T, Word32T>> {
        self.unchecked_cast::<PairT<Word32T, Word32T>>(self.raw_assembler().int32_pair_add(
            lhs_lo_word.to_node_ptr(),
            lhs_hi_word.to_node_ptr(),
            rhs_lo_word.to_node_ptr(),
            rhs_hi_word.to_node_ptr(),
        ))
    }

    pub unsafe fn int32_pair_sub(
        &self,
        lhs_lo_word: TNode<Word32T>,
        lhs_hi_word: TNode<Word32T>,
        rhs_lo_word: TNode<Word32T>,
        rhs_hi_word: TNode<Word32T>,
    ) -> TNode<PairT<Word32T, Word32T>> {
        self.unchecked_cast::<PairT<Word32T, Word32T>>(self.raw_assembler().int32_pair_sub(
            lhs_lo_word.to_node_ptr(),
            lhs_hi_word.to_node_ptr(),
            rhs_lo_word.to_node_ptr(),
            rhs_hi_word.to_node_ptr(),
        ))
    }

    pub unsafe fn word_shl_word_t_i32(&self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            self.word_shl_word_t(value, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(shift as isize)))
        } else {
            value
        }
    }

    pub unsafe fn word_shr_word_t_i32(&self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            self.word_shr_word_t(value, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(shift as isize)))
        } else {
            value
        }
    }

    pub unsafe fn word_sar_word_t_i32(&self, value: TNode<WordT>, shift: i32) -> TNode<WordT> {
        if shift != 0 {
            self.word_sar_word_t(value, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(shift as isize)))
        } else {
            value
        }
    }

    pub unsafe fn word32_shr_word32_t_i32(&self, value: TNode<Word32T>, shift: i32) -> TNode<Word32T> {
        if shift != 0 {
            self.word32_shr_word32_t(value, TNode::from_t_node_int32_t(self.int32_constant(shift)))
        } else {
            value
        }
    }

    pub unsafe fn word32_sar_word32_t_i32(&self, value: TNode<Word32T>, shift: i32) -> TNode<Word32T> {
        if shift != 0 {
            self.word32_sar_word32_t(value, TNode::from_t_node_int32_t(self.int32_constant(shift)))
        } else {
            value
        }
    }

    pub unsafe fn int_ptr_equal(&self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if self.try_to_int_ptr_constant_integral_t(TNode::<IntegralT>::from_t_node_word_t(left), lhs.p())
            && self.try_to_int_ptr_constant_integral_t(TNode::<IntegralT>::from_t_node_word_t(right), rhs.p())
        {
            return self.bool_constant(lhs == rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().int_ptr_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    pub unsafe fn word_equal(&self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if self.try_to_int_ptr_constant_integral_t(TNode::<IntegralT>::from_t_node_word_t(left), lhs.p())
            && self.try_to_int_ptr_constant_integral_t(TNode::<IntegralT>::from_t_node_word_t(right), rhs.p())
        {
            return self.bool_constant(lhs == rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().word_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    pub unsafe fn word_not_equal(&self, left: TNode<WordT>, right: TNode<WordT>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if self.try_to_int_ptr_constant_integral_t(TNode::<IntegralT>::from_t_node_word_t(left), lhs.p())
            && self.try_to_int_ptr_constant_integral_t(TNode::<IntegralT>::from_t_node_word_t(right), rhs.p())
        {
            return self.bool_constant(lhs != rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().word_not_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    pub unsafe fn word32_equal_word32_t(&self, left: TNode<Word32T>, right: TNode<Word32T>) -> TNode<BoolT> {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if self.try_to_int32_constant(TNode::<IntegralT>::from_t_node_word32_t(left), lhs.p())
            && self.try_to_int32_constant(TNode::<IntegralT>::from_t_node_word32_t(right), rhs.p())
        {
            return self.bool_constant(lhs == rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().word32_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    pub unsafe fn word32_not_equal(&self, left: TNode<Word32T>, right: TNode<Word32T>) -> TNode<BoolT> {
        let mut lhs: i32 = 0;
        let mut rhs: i32 = 0;
        if self.try_to_int32_constant(TNode::<IntegralT>::from_t_node_word32_t(left), lhs.p())
            && self.try_to_int32_constant(TNode::<IntegralT>::from_t_node_word32_t(right), rhs.p())
        {
            return self.bool_constant(lhs != rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().word32_not_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    pub unsafe fn word64_equal(&self, left: TNode<Word64T>, right: TNode<Word64T>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if self.try_to_int64_constant(TNode::<IntegralT>::from_t_node_word64_t(left), lhs.p())
            && self.try_to_int64_constant(TNode::<IntegralT>::from_t_node_word64_t(right), rhs.p())
        {
            return self.bool_constant(lhs == rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().word64_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    pub unsafe fn word64_not_equal(&self, left: TNode<Word64T>, right: TNode<Word64T>) -> TNode<BoolT> {
        let mut lhs: isize = 0;
        let mut rhs: isize = 0;
        if self.try_to_int64_constant(TNode::<IntegralT>::from_t_node_word64_t(left), lhs.p())
            && self.try_to_int64_constant(TNode::<IntegralT>::from_t_node_word64_t(right), rhs.p())
        {
            return self.bool_constant(lhs != rhs);
        }
        self.unchecked_cast::<BoolT>(self.raw_assembler().word64_not_equal(left.to_node_ptr(), right.to_node_ptr()))
    }

    /// No-op on 32-bit, otherwise zero extend.
    pub unsafe fn change_uint32_to_word(&self, value: TNode<Word32T>) -> TNode<UintPtrT> {
        if self.raw_assembler().machine().is64() {
            return self.unchecked_cast::<UintPtrT>(self.raw_assembler().change_uint32_to_uint64(value.to_node_ptr()));
        }
        self.reinterpret_cast::<UintPtrT>(value.to_node_ptr())
    }

    /// No-op on 32-bit, otherwise sign extend.
    pub unsafe fn change_int32_to_int_ptr(&self, value: TNode<Word32T>) -> TNode<IntPtrT> {
        if self.raw_assembler().machine().is64() {
            return self.unchecked_cast::<IntPtrT>(self.raw_assembler().change_int32_to_int64(value.to_node_ptr()));
        }
        self.reinterpret_cast::<IntPtrT>(value.to_node_ptr())
    }

    /// Changes a double to an inptr_t for pointer arithmetic outside of Smi range.
    /// Assumes that the double can be exactly represented as an int.
    pub unsafe fn change_float64_to_int_ptr(&self, value: TNode<Float64T>) -> TNode<IntPtrT> {
        if self.raw_assembler().machine().is64() {
            return self.unchecked_cast::<IntPtrT>(self.raw_assembler().change_float64_to_int64(value.to_node_ptr()));
        }
        self.unchecked_cast::<IntPtrT>(self.raw_assembler().change_float64_to_int32(value.to_node_ptr()))
    }

    pub unsafe fn change_float64_to_uint_ptr(&self, value: TNode<Float64T>) -> TNode<UintPtrT> {
        if self.raw_assembler().machine().is64() {
            return self.unchecked_cast::<UintPtrT>(self.raw_assembler().change_float64_to_uint64(value.to_node_ptr()));
        }
        self.unchecked_cast::<UintPtrT>(self.raw_assembler().change_float64_to_uint32(value.to_node_ptr()))
    }

    /// Same in the opposite direction.
    pub unsafe fn change_uint_ptr_to_float64(&self, value: TNode<UintPtrT>) -> TNode<Float64T> {
        if self.raw_assembler().machine().is64() {
            return self.change_uint64_to_float64(self.reinterpret_cast::<Uint64T>(value.to_node_ptr()));
        }
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_uint32_to_float64(value.to_node_ptr()))
    }

    pub unsafe fn change_uint64_to_float64(&self, value: TNode<Uint64T>) -> TNode<Float64T> {
        rt::dcheck!(self.raw_assembler().machine().is64());
        // TODO(turbofan): Maybe we should introduce a change_uint64_to_float64
        // machine operator to TurboFan here?
        self.unchecked_cast::<Float64T>(self.raw_assembler().round_uint64_to_float64(value.to_node_ptr()))
    }

    /// Changes an intptr_t to a double, e.g. for storing an element index
    /// outside Smi range in a HeapNumber. Lossless on 32-bit,
    /// rounds on 64-bit (which doesn't affect valid element indices).
    pub unsafe fn round_int_ptr_to_float64(&self, value: Ptr<Node>) -> TNode<Float64T> {
        if self.raw_assembler().machine().is64() {
            return self.unchecked_cast::<Float64T>(self.raw_assembler().round_int64_to_float64(value));
        }
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_int32_to_float64(value))
    }

    /// Truncates a float to a 32-bit integer. If the float is outside of 32-bit
    /// range, make sure that overflow detection is easy. In particular, return
    /// int_min instead of int_max on arm platforms by using parameter
    /// SetOverflowToMin.
    pub unsafe fn truncate_float32_to_int32(&self, value: TNode<Float32T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(
            self.raw_assembler().truncate_float32_to_int32(value.to_node_ptr(), TruncateKind::SetOverflowToMin),
        )
    }

    pub unsafe fn truncate_float64_to_int64(&self, value: TNode<Float64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(
            self.raw_assembler().truncate_float64_to_int64(value.to_node_ptr(), TruncateKind::SetOverflowToMin),
        )
    }

    pub unsafe fn bitcast_float32_to_int32(&self, a: TNode<Float32T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().bitcast_float32_to_int32(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_float64_to_int64(&self, a: TNode<Float64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().bitcast_float64_to_int64(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_int32_to_float32(&self, a: TNode<Word32T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().bitcast_int32_to_float32(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_int64_to_float64(&self, a: TNode<Int64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().bitcast_int64_to_float64(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_maybe_object_to_word(&self, a: TNode<MaybeObject>) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.raw_assembler().bitcast_maybe_object_to_word(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_tagged_to_word(&self, a: TNode<Object>) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(self.raw_assembler().bitcast_tagged_to_word(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_tagged_to_word_for_tag_and_smi_bits(&self, a: TNode<UnionHeapObject>) -> TNode<IntPtrT> {
        self.unchecked_cast::<IntPtrT>(
            self.raw_assembler().bitcast_tagged_to_word_for_tag_and_smi_bits(a.to_node_ptr()),
        )
    }

    pub unsafe fn bitcast_word_to_tagged(&self, a: TNode<WordT>) -> TNode<Object> {
        self.unchecked_cast::<Object>(self.raw_assembler().bitcast_word_to_tagged(a.to_node_ptr()))
    }

    pub unsafe fn bitcast_word_to_tagged_signed(&self, a: TNode<WordT>) -> TNode<Smi> {
        self.unchecked_cast::<Smi>(self.raw_assembler().bitcast_word_to_tagged_signed(a.to_node_ptr()))
    }

    pub unsafe fn change_float16_raw_bits_to_float64(&self, a: TNode<Float16RawBitsT>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_float16_raw_bits_to_float64(a.to_node_ptr()))
    }

    pub unsafe fn change_float32_to_float64(&self, a: TNode<Float32T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_float32_to_float64(a.to_node_ptr()))
    }

    pub unsafe fn change_float64_to_int64(&self, a: TNode<Float64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().change_float64_to_int64(a.to_node_ptr()))
    }

    pub unsafe fn change_float64_to_uint32(&self, a: TNode<Float64T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().change_float64_to_uint32(a.to_node_ptr()))
    }

    pub unsafe fn change_float64_to_uint64(&self, a: TNode<Float64T>) -> TNode<Uint64T> {
        self.unchecked_cast::<Uint64T>(self.raw_assembler().change_float64_to_uint64(a.to_node_ptr()))
    }

    pub unsafe fn change_int32_to_float64(&self, a: TNode<Int32T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_int32_to_float64(a.to_node_ptr()))
    }

    pub unsafe fn change_int32_to_int64(&self, a: TNode<Int32T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().change_int32_to_int64(a.to_node_ptr()))
    }

    pub unsafe fn change_int64_to_float64(&self, a: TNode<Int64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_int64_to_float64(a.to_node_ptr()))
    }

    pub unsafe fn change_uint32_to_float64(&self, a: TNode<Word32T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().change_uint32_to_float64(a.to_node_ptr()))
    }

    pub unsafe fn change_uint32_to_uint64(&self, a: TNode<Word32T>) -> TNode<Uint64T> {
        self.unchecked_cast::<Uint64T>(self.raw_assembler().change_uint32_to_uint64(a.to_node_ptr()))
    }

    pub unsafe fn float32_abs(&self, a: TNode<Float32T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().float32_abs(a.to_node_ptr()))
    }

    pub unsafe fn float64_abs(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_abs(a.to_node_ptr()))
    }

    pub unsafe fn float64_acos(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_acos(a.to_node_ptr()))
    }

    pub unsafe fn float64_acosh(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_acosh(a.to_node_ptr()))
    }

    pub unsafe fn float64_asin(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_asin(a.to_node_ptr()))
    }

    pub unsafe fn float64_asinh(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_asinh(a.to_node_ptr()))
    }

    pub unsafe fn float64_atan(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_atan(a.to_node_ptr()))
    }

    pub unsafe fn float64_atanh(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_atanh(a.to_node_ptr()))
    }

    pub unsafe fn float64_cbrt(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_cbrt(a.to_node_ptr()))
    }

    pub unsafe fn float64_cos(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_cos(a.to_node_ptr()))
    }

    pub unsafe fn float64_cosh(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_cosh(a.to_node_ptr()))
    }

    pub unsafe fn float64_exp(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_exp(a.to_node_ptr()))
    }

    pub unsafe fn float64_expm1(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_expm1(a.to_node_ptr()))
    }

    pub unsafe fn float64_extract_high_word32(&self, a: TNode<Float64T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().float64_extract_high_word32(a.to_node_ptr()))
    }

    pub unsafe fn float64_extract_low_word32(&self, a: TNode<Float64T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().float64_extract_low_word32(a.to_node_ptr()))
    }

    pub unsafe fn float64_log(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_log(a.to_node_ptr()))
    }

    pub unsafe fn float64_log10(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_log10(a.to_node_ptr()))
    }

    pub unsafe fn float64_log1p(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_log1p(a.to_node_ptr()))
    }

    pub unsafe fn float64_log2(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_log2(a.to_node_ptr()))
    }

    pub unsafe fn float64_neg(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_neg(a.to_node_ptr()))
    }

    pub unsafe fn float64_round_down(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_round_down(a.to_node_ptr()))
    }

    pub unsafe fn float64_round_ties_even(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_round_ties_even(a.to_node_ptr()))
    }

    pub unsafe fn float64_round_truncate(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_round_truncate(a.to_node_ptr()))
    }

    pub unsafe fn float64_round_up(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_round_up(a.to_node_ptr()))
    }

    pub unsafe fn float64_silence_nan(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_silence_nan(a.to_node_ptr()))
    }

    pub unsafe fn float64_sin(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_sin(a.to_node_ptr()))
    }

    pub unsafe fn float64_sinh(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_sinh(a.to_node_ptr()))
    }

    pub unsafe fn float64_sqrt(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_sqrt(a.to_node_ptr()))
    }

    pub unsafe fn float64_tan(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_tan(a.to_node_ptr()))
    }

    pub unsafe fn float64_tanh(&self, a: TNode<Float64T>) -> TNode<Float64T> {
        self.unchecked_cast::<Float64T>(self.raw_assembler().float64_tanh(a.to_node_ptr()))
    }

    pub unsafe fn i8x16_bit_mask(&self, a: TNode<I8x16T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().i8x16_bit_mask(a.to_node_ptr()))
    }

    pub unsafe fn i8x16_splat(&self, a: TNode<Int32T>) -> TNode<I8x16T> {
        self.unchecked_cast::<I8x16T>(self.raw_assembler().i8x16_splat(a.to_node_ptr()))
    }

    pub unsafe fn int32_abs_with_overflow(&self, a: TNode<Int32T>) -> TNode<PairT<Int32T, BoolT>> {
        self.unchecked_cast::<PairT<Int32T, BoolT>>(self.raw_assembler().int32_abs_with_overflow(a.to_node_ptr()))
    }

    pub unsafe fn int64_abs_with_overflow(&self, a: TNode<Int64T>) -> TNode<PairT<Int64T, BoolT>> {
        self.unchecked_cast::<PairT<Int64T, BoolT>>(self.raw_assembler().int64_abs_with_overflow(a.to_node_ptr()))
    }

    pub unsafe fn int_ptr_abs_with_overflow(&self, a: TNode<IntPtrT>) -> TNode<PairT<IntPtrT, BoolT>> {
        self.unchecked_cast::<PairT<IntPtrT, BoolT>>(self.raw_assembler().int_ptr_abs_with_overflow(a.to_node_ptr()))
    }

    pub unsafe fn round_float64_to_int32(&self, a: TNode<Float64T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().round_float64_to_int32(a.to_node_ptr()))
    }

    pub unsafe fn round_int32_to_float32(&self, a: TNode<Int32T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().round_int32_to_float32(a.to_node_ptr()))
    }

    pub unsafe fn stack_pointer_greater_than(&self, a: TNode<WordT>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().stack_pointer_greater_than(a.to_node_ptr()))
    }

    pub unsafe fn truncate_float64_to_float16_raw_bits(&self, a: TNode<Float64T>) -> TNode<Float16RawBitsT> {
        self.unchecked_cast::<Float16RawBitsT>(
            self.raw_assembler().truncate_float64_to_float16_raw_bits(a.to_node_ptr()),
        )
    }

    pub unsafe fn truncate_float64_to_float32(&self, a: TNode<Float64T>) -> TNode<Float32T> {
        self.unchecked_cast::<Float32T>(self.raw_assembler().truncate_float64_to_float32(a.to_node_ptr()))
    }

    pub unsafe fn truncate_float64_to_word32(&self, a: TNode<Float64T>) -> TNode<Uint32T> {
        self.unchecked_cast::<Uint32T>(self.raw_assembler().truncate_float64_to_word32(a.to_node_ptr()))
    }

    pub unsafe fn truncate_int64_to_int32(&self, a: TNode<Int64T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().truncate_int64_to_int32(a.to_node_ptr()))
    }

    pub unsafe fn word32_binary_not(&self, a: TNode<Word32T>) -> TNode<BoolT> {
        self.unchecked_cast::<BoolT>(self.raw_assembler().word32_binary_not(a.to_node_ptr()))
    }

    pub unsafe fn word32_bitwise_not_word32_t(&self, a: TNode<Word32T>) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().word32_bitwise_not(a.to_node_ptr()))
    }

    pub unsafe fn word32_clz(&self, a: TNode<Word32T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().word32_clz(a.to_node_ptr()))
    }

    pub unsafe fn word32_ctz(&self, a: TNode<Word32T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().word32_ctz(a.to_node_ptr()))
    }

    pub unsafe fn word32_popcnt(&self, a: TNode<Word32T>) -> TNode<Int32T> {
        self.unchecked_cast::<Int32T>(self.raw_assembler().word32_popcnt(a.to_node_ptr()))
    }

    pub unsafe fn word64_clz(&self, a: TNode<Word64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().word64_clz(a.to_node_ptr()))
    }

    pub unsafe fn word64_ctz(&self, a: TNode<Word64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().word64_ctz(a.to_node_ptr()))
    }

    pub unsafe fn word64_not_word64_t(&self, a: TNode<Word64T>) -> TNode<Word64T> {
        self.unchecked_cast::<Word64T>(self.raw_assembler().word64_not(a.to_node_ptr()))
    }

    pub unsafe fn word64_popcnt(&self, a: TNode<Word64T>) -> TNode<Int64T> {
        self.unchecked_cast::<Int64T>(self.raw_assembler().word64_popcnt(a.to_node_ptr()))
    }

    pub unsafe fn word_not_word_t(&self, a: TNode<WordT>) -> TNode<WordT> {
        self.unchecked_cast::<WordT>(self.raw_assembler().word_not(a.to_node_ptr()))
    }

    /// Load raw memory location.
    pub unsafe fn load_machine_type(&self, type_: MachineType, base: Ptr<Node>) -> Ptr<Node> {
        self.raw_assembler().load(type_, base)
    }

    pub unsafe fn load_machine_type_with_offset(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        offset: Ptr<Node>,
    ) -> Ptr<Node> {
        self.raw_assembler().load_with_index(type_, base, offset)
    }

    pub unsafe fn load_immutable_machine_type(&self, type_: MachineType, base: Ptr<Node>) -> Ptr<Node> {
        self.raw_assembler().load_immutable(type_, base)
    }

    pub unsafe fn load_immutable_machine_type_with_offset(
        &self,
        type_: MachineType,
        base: Ptr<Node>,
        offset: Ptr<Node>,
    ) -> Ptr<Node> {
        self.raw_assembler().load_immutable_with_index(type_, base, offset)
    }

    /// Load uncompressed tagged value from (most likely off JS heap) memory
    /// location.
    pub unsafe fn load_full_tagged(&self, base: Ptr<Node>) -> TNode<Object> {
        self.bitcast_word_to_tagged(TNode::<WordT>::from_t_node_raw_ptr_t(
            self.load::<RawPtrT, MachineTypeOf<RawPtrT>>(base),
        ))
    }

    pub unsafe fn load_full_tagged_with_offset(&self, base: Ptr<Node>, offset: TNode<IntPtrT>) -> TNode<Object> {
        // Please use load_from_object(MachineType::map_in_header(), object,
        // int_ptr_constant(-kHeapObjectTag)) instead.
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.bitcast_word_to_tagged(TNode::<WordT>::from_t_node_raw_ptr_t(
            self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(base, TNode::from_t_node_int_ptr_t(offset)),
        ))
    }

    // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
    pub unsafe fn atomic_load_machine_type(
        &self,
        type_: MachineType,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> Ptr<Node> {
        self.raw_assembler().atomic_load(
            AtomicLoadParameters::new(type_, order, MemoryAccessKind::Normal),
            base.to_node_ptr(),
            offset.to_node_ptr(),
        )
    }

    pub unsafe fn load_from_object(
        &self,
        type_: MachineType,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> Ptr<Node> {
        self.raw_assembler().load_from_object(type_, object.to_node_ptr(), offset.to_node_ptr())
    }

    pub unsafe fn load_protected_pointer_from_object(
        &self,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> Ptr<Node> {
        self.raw_assembler().load_protected_pointer_from_object(object.to_node_ptr(), offset.to_node_ptr())
    }

    pub unsafe fn load_root_map_word(&self, root_index: RootIndex) -> TNode<UnionHeapObject> {
        TNode::from_t_node_object(self.load_root(root_index))
    }

    /// Load a value from the root array.
    /// If map packing is enabled, LoadRoot for a root map returns the unpacked map
    /// word (i.e., the map). Use load_root_map_word to obtain the packed map word
    /// instead.
    pub unsafe fn load_root(&self, root_index: RootIndex) -> TNode<Object> {
        if RootsTable::is_immortal_immovable(root_index) {
            let root = self.isolate().root_handle(root_index);
            if is_smi_object(root.deref_object()) {
                return TNode::from_t_node_smi(
                    self.smi_constant_smi(casting::cast::<Smi, Object, _, _>(root.deref_object())),
                );
            } else {
                return TNode::from_t_node_heap_object(self.heap_constant_maybe_hole(casting::cast::<
                    HeapObject,
                    Object,
                    _,
                    _,
                >(root)));
            }
        }
        let roots_table = self.isolate_field(IsolateFieldId::RootsTable);
        let offset = RootsTable::offset_of(root_index);
        self.unchecked_cast_t_node::<Object, _>(
            self.load_full_tagged_with_offset(roots_table.to_node_ptr(), self.int_ptr_constant(offset as isize)),
        )
    }

    pub unsafe fn unaligned_load_machine_type(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
    ) -> Ptr<Node> {
        self.raw_assembler().unaligned_load(type_, base.to_node_ptr(), offset.to_node_ptr())
    }

    /// Store value to raw memory location.
    pub unsafe fn store(&self, base: Ptr<Node>, value: Ptr<Node>) {
        self.raw_assembler().store(MachineRepresentation::Tagged, base, value, WriteBarrierKind::FullWriteBarrier);
    }

    pub unsafe fn store_to_object(
        &self,
        rep: MachineRepresentation,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
        value: Ptr<Node>,
        write_barrier: StoreToObjectWriteBarrier,
    ) {
        let mut write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
        match write_barrier {
            StoreToObjectWriteBarrier::Full => {
                write_barrier_kind = WriteBarrierKind::FullWriteBarrier;
            }
            StoreToObjectWriteBarrier::Map => {
                write_barrier_kind = WriteBarrierKind::MapWriteBarrier;
            }
            StoreToObjectWriteBarrier::None => {
                if can_be_tagged_pointer(rep) {
                    write_barrier_kind = WriteBarrierKind::AssertNoWriteBarrier;
                } else {
                    write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                }
            }
        }
        self.raw_assembler().store_to_object(
            rep,
            object.to_node_ptr(),
            offset.to_node_ptr(),
            value,
            write_barrier_kind,
        );
    }

    pub unsafe fn optimized_store_field(
        &self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: Ptr<Node>,
    ) {
        self.raw_assembler().optimized_store_field(
            rep,
            object.to_node_ptr(),
            offset,
            value,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_trusted_pointer_field(
        &self,
        object: TNode<HeapObject>,
        offset: i32,
        tag: TrustedPointerTag,
        value: Ptr<Node>,
    ) {
        self.raw_assembler().optimized_store_trusted_pointer_field(
            object.to_node_ptr(),
            offset,
            tag,
            value,
            WriteBarrierKind::TrustedPointerWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_trusted_pointer_field_no_write_barrier(
        &self,
        object: TNode<HeapObject>,
        offset: i32,
        tag: TrustedPointerTag,
        value: Ptr<Node>,
    ) {
        self.raw_assembler().optimized_store_trusted_pointer_field(
            object.to_node_ptr(),
            offset,
            tag,
            value,
            WriteBarrierKind::NoWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_field_assert_no_write_barrier(
        &self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: Ptr<Node>,
    ) {
        self.raw_assembler().optimized_store_field(
            rep,
            object.to_node_ptr(),
            offset,
            value,
            WriteBarrierKind::AssertNoWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_field_unsafe_no_write_barrier(
        &self,
        rep: MachineRepresentation,
        object: TNode<HeapObject>,
        offset: i32,
        value: Ptr<Node>,
    ) {
        self.raw_assembler().optimized_store_field(
            rep,
            object.to_node_ptr(),
            offset,
            value,
            WriteBarrierKind::NoWriteBarrier,
        );
    }

    pub unsafe fn optimized_store_map(&self, object: TNode<HeapObject>, map: TNode<Map>) {
        self.raw_assembler().optimized_store_map(
            object.to_node_ptr(),
            map.to_node_ptr(),
            WriteBarrierKind::MapWriteBarrier,
        );
    }

    pub unsafe fn store_with_value(&self, base: Ptr<Node>, offset: Ptr<Node>, value: Ptr<Node>) {
        // Please use optimized_store_map(base, value) instead.
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.raw_assembler().store_node(
            MachineRepresentation::Tagged,
            base,
            offset,
            value,
            WriteBarrierKind::FullWriteBarrier,
        );
    }

    pub unsafe fn store_ephemeron_key(&self, base: Ptr<Node>, offset: Ptr<Node>, value: Ptr<Node>) {
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.raw_assembler().store_node(
            MachineRepresentation::Tagged,
            base,
            offset,
            value,
            WriteBarrierKind::EphemeronKeyWriteBarrier,
        );
    }

    pub unsafe fn store_no_write_barrier(&self, rep: MachineRepresentation, base: Ptr<Node>, value: Ptr<Node>) {
        self.raw_assembler().store(
            rep,
            base,
            value,
            if can_be_tagged_pointer(rep) {
                WriteBarrierKind::AssertNoWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            },
        );
    }

    pub unsafe fn store_no_write_barrier_with_value(
        &self,
        rep: MachineRepresentation,
        base: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) {
        // Please use optimized_store_map(base, value) instead.
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.raw_assembler().store_node(
            rep,
            base,
            offset,
            value,
            if can_be_tagged_pointer(rep) {
                WriteBarrierKind::AssertNoWriteBarrier
            } else {
                WriteBarrierKind::NoWriteBarrier
            },
        );
    }

    pub unsafe fn unaligned_store_no_write_barrier(
        &self,
        rep: MachineRepresentation,
        base: TNode<BytecodeArray>,
        offset: TNode<IntPtrT>,
        value: Ptr<Node>,
    ) {
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        if self.unaligned_store_supported(rep) {
            self.raw_assembler().store_node(
                rep,
                base.to_node_ptr(),
                offset.to_node_ptr(),
                value,
                if can_be_tagged_pointer(rep) {
                    WriteBarrierKind::AssertNoWriteBarrier
                } else {
                    WriteBarrierKind::NoWriteBarrier
                },
            );
        } else {
            let base_raw = self.bitcast_tagged_to_word(TNode::from_t_node_bytecode_array(base)).to_node_ptr();
            self.raw_assembler().unaligned_store_with_value(rep, base_raw, offset.to_node_ptr(), value);
        }
    }

    pub unsafe fn unsafe_store_no_write_barrier(&self, rep: MachineRepresentation, base: Ptr<Node>, value: Ptr<Node>) {
        self.raw_assembler().store(rep, base, value, WriteBarrierKind::NoWriteBarrier);
    }

    pub unsafe fn unsafe_store_no_write_barrier_with_value(
        &self,
        rep: MachineRepresentation,
        base: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
    ) {
        // Please use optimized_store_map(base, value) instead.
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.raw_assembler().store_node(rep, base, offset, value, WriteBarrierKind::NoWriteBarrier);
    }

    /// Stores uncompressed tagged value to (most likely off JS heap) memory
    /// location without write barrier.
    pub unsafe fn store_full_tagged_no_write_barrier(&self, base: TNode<RawPtrT>, tagged_value: TNode<Object>) {
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            base.to_node_ptr(),
            self.bitcast_tagged_to_word(tagged_value).to_node_ptr(),
        );
    }

    pub unsafe fn store_full_tagged_no_write_barrier_int_ptr_t(
        &self,
        base: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
        tagged_value: TNode<Object>,
    ) {
        // Please use optimized_store_map(base, tagged_value) instead.
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.store_no_write_barrier_with_value(
            MachineType::PointerRepresentation(),
            base.to_node_ptr(),
            offset.to_node_ptr(),
            self.bitcast_tagged_to_word(tagged_value).to_node_ptr(),
        );
    }

    pub unsafe fn atomic_store(
        &self,
        rep: MachineRepresentation,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        value: TNode<Word32T>,
    ) {
        // DCHECK(!raw_assembler()->IsMapOffsetConstantMinusTag(offset));
        self.raw_assembler().atomic_store(
            AtomicStoreParameters::new(rep, WriteBarrierKind::NoWriteBarrier, order, MemoryAccessKind::Normal),
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    /// {value_high} is used for 64-bit stores on 32-bit platforms, must be
    /// nullptr in other cases.
    pub unsafe fn atomic_store64(
        &self,
        order: AtomicMemoryOrder,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        value: TNode<UintPtrT>,
        value_high: TNode<UintPtrT>,
    ) {
        self.raw_assembler().atomic_store64(
            AtomicStoreParameters::new(
                MachineRepresentation::Word64,
                WriteBarrierKind::NoWriteBarrier,
                order,
                MemoryAccessKind::Normal,
            ),
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
            value_high.to_node_ptr(),
        );
    }

    pub unsafe fn atomic_add(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_add(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_sub(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_sub(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_and(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_and(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_or(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_or(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        ))
    }

    pub unsafe fn atomic_xor(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_xor(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        ))
    }

    /// Exchange value at raw memory location
    pub unsafe fn atomic_exchange(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_exchange(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        ))
    }

    /// Compare and Exchange value at raw memory location
    pub unsafe fn atomic_compare_exchange(
        &self,
        type_: MachineType,
        base: TNode<RawPtrT>,
        offset: TNode<WordT>,
        old_value: TNode<Word32T>,
        new_value: TNode<Word32T>,
    ) -> TNode<Word32T> {
        self.unchecked_cast::<Word32T>(self.raw_assembler().atomic_compare_exchange(
            type_,
            base.to_node_ptr(),
            offset.to_node_ptr(),
            old_value.to_node_ptr(),
            new_value.to_node_ptr(),
        ))
    }

    pub unsafe fn memory_barrier(&self, order: AtomicMemoryOrder) { self.raw_assembler().memory_barrier(order); }

    /// Store a value to the root array.
    pub unsafe fn store_root(&self, root_index: RootIndex, value: TNode<Object>) {
        rt::dcheck!(!RootsTable::is_immortal_immovable(root_index));
        let roots_table = self.isolate_field(IsolateFieldId::RootsTable);
        let offset = RootsTable::offset_of(root_index);
        self.store_full_tagged_no_write_barrier_int_ptr_t(
            TNode::<RawPtrT>::from_t_node_external_reference(roots_table),
            self.int_ptr_constant(offset as isize),
            value,
        );
    }

    /// No-op that guarantees that the value is kept alive till this point even
    /// if GC happens.
    pub unsafe fn retain(&self, value: TNode<Object>) { self.raw_assembler().retain(value.to_node_ptr()); }

    // DCHECK_LT(index, value->op()->value_output_count());
    pub unsafe fn projection_i32(&self, index: i32, value: Ptr<Node>) -> Ptr<Node> {
        self.raw_assembler().projection(index, value)
    }

    /// Optimized memory operations that map to Turbofan simplified nodes.
    pub unsafe fn optimized_allocate(&self, size: TNode<IntPtrT>, allocation: AllocationType) -> TNode<HeapObject> {
        self.unchecked_cast::<HeapObject>(self.raw_assembler().optimized_allocate(size.to_node_ptr(), allocation))
    }

    pub unsafe fn handle_exception(&self, node: Ptr<Node>) {
        if self.state.exception_handler_labels.empty() {
            return;
        }
        let label = *self.state.exception_handler_labels.back_mut();
        if node.op().has_property(OperatorProperty::NoThrow) {
            return;
        }
        rt::object!(success = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(exception = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::Deferred));
        success.merge_variables();
        exception.merge_variables();
        self.raw_assembler().continuations(node, success.label, exception.label);
        self.bind(exception);
        let op = self.raw_assembler().common().if_exception();
        let exception_value = self.raw_assembler().add_node_with_n1_with_arg(op, node, node);
        label.add_inputs(cast!(self, exception_value, JSAny));
        self.goto(label.plain_label());
        self.bind(success);
        self.raw_assembler().add_node_with_n1_operator(self.raw_assembler().common().if_success(), node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeArray<const MAX_SIZE: usize> {
    pub arr: [Ptr<Node>; MAX_SIZE],
    pub ptr: Ptr<Ptr<Node>>,
}

impl<const MAX_SIZE: usize> NodeArray<MAX_SIZE> {
    #[inline]
    pub unsafe fn construct(&self) { self.m().ptr = self.arr.p().cast(); }

    #[inline]
    pub unsafe fn add(&self, node: Ptr<Node>) {
        // DCHECK_GT(MAX_SIZE, size());
        let v = self.ptr;
        self.m().ptr = v.add(1);
        *v.m() = node;
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<Ptr<Node>> { self.arr.p().cast() }

    #[inline]
    pub unsafe fn size(&self) -> i32 { rt::ptr_diff(self.ptr, self.arr.p().cast::<Ptr<Node>>()) as i32 }
}

impl CodeAssembler {
    pub unsafe fn call_runtime_impl(
        &self,
        function: FunctionId,
        context: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) -> Ptr<Node> {
        let result_size = Runtime::function_for_id(function).result_size as i32;
        let switch_to_the_central_stack = matches!(
            self.state.kind,
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION | CodeKind::JS_TO_WASM_FUNCTION
        ) || self.state.builtin == builtin::JSToWasmWrapper
            || self.state.builtin == builtin::JSToWasmHandleReturns
            || self.state.builtin == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::is_wasm_builtin_id(self.state.builtin);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code = self.heap_constant_no_hole(self.isolate().builtins().code_handle(centry));
        // DCHECK_GE(kMaxNumArgs, args.size());
        let argc = args.size() as i32;
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.zone(),
            function,
            argc,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if Runtime::may_allocate(function) {
                CallDescriptorFlag::NoFlags
            } else {
                CallDescriptorFlag::NoAllocate
            }),
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = self.external_constant(ExternalReference::create_function_id(function));
        let arity = self.int32_constant(argc);
        rt::local!(inputs = NodeArray::<11>::construct());
        (*inputs).add(centry_code.to_node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            (*inputs).add(arg.to_node_ptr());
        }
        (*inputs).add(ref_.to_node_ptr());
        (*inputs).add(arity.to_node_ptr());
        (*inputs).add(context.to_node_ptr());
        self.call_prologue();
        let return_value = self.raw_assembler().call_n(call_descriptor, inputs.size(), inputs.data());
        self.handle_exception(return_value);
        self.call_epilogue();
        return_value
    }

    pub unsafe fn builtin(&self) -> Builtin { self.state().builtin }

    pub unsafe fn switch_to_the_central_stack(&self) -> TNode<RawPtrT> {
        let do_switch = self.external_constant(ExternalReference::wasm_switch_to_the_central_stack_for_js());
        let central_stack_sp = TNode::<RawPtrT>::unchecked_cast(self.call_c_function_with_2_cargs(
            do_switch.to_node_ptr(),
            optional_3::from_value(MachineType::Pointer()),
            make_pair::<MachineType, TNode<ExternalReference>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                self.external_constant(ExternalReference::isolate_address()),
            ),
            make_pair::<MachineType, TNode<RawPtrT>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                self.load_frame_pointer(),
            ),
        ));
        let old_sp = self.load_stack_pointer();
        self.set_stack_pointer(central_stack_sp);
        old_sp
    }

    /// Switch the SP back to the secondary stack after switching to the central
    /// stack.
    pub unsafe fn switch_from_the_central_stack(&self, old_sp: TNode<RawPtrT>) {
        let do_switch = self.external_constant(ExternalReference::wasm_switch_from_the_central_stack_for_js());
        rt::object!(skip = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::<WordT>::from_t_node_raw_ptr_t(old_sp),
                TNode::from_t_node_uint_ptr_t(self.uint_ptr_constant(0)),
            )),
            skip,
            GotoHint::None,
        );
        self.call_c_function_with_carg(
            do_switch.to_node_ptr(),
            optional_3::from_value(MachineType::Pointer()),
            make_pair::<MachineType, TNode<ExternalReference>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                self.external_constant(ExternalReference::isolate_address()),
            ),
        );
        self.set_stack_pointer(old_sp);
        self.goto(skip);
        self.bind(skip);
    }

    /// If the current code is running on a secondary stack, move the stack pointer
    /// to the central stack (but not the frame pointer) and adjust the stack
    /// limit. Returns the old stack pointer, or nullptr if no switch was
    /// performed.
    pub unsafe fn switch_to_the_central_stack_if_needed(&self) -> TNode<RawPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            old_sp = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.pointer_constant(Ptr::null()), self.p())
        );
        rt::object!(no_switch = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(end = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred)); // -> return value of the call (kTaggedPointer)
        let is_on_central_stack_flag = self.load_uint8_from_root_register(
            self.int_ptr_constant(IsolateData::is_on_central_stack_flag_offset() as isize),
        );
        self.goto_if(TNode::from_t_node_uint8_t(is_on_central_stack_flag), no_switch, GotoHint::None);
        old_sp.assign(self.switch_to_the_central_stack());
        self.goto(no_switch);
        self.bind(no_switch);
        old_sp.value()
    }

    pub unsafe fn tail_call_runtime_impl(
        &self,
        function: FunctionId,
        arity: TNode<Int32T>,
        context: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) {
        let result_size = Runtime::function_for_id(function).result_size as i32;
        let switch_to_the_central_stack = matches!(
            self.state.kind,
            CodeKind::WASM_FUNCTION | CodeKind::WASM_TO_JS_FUNCTION | CodeKind::JS_TO_WASM_FUNCTION
        ) || self.state.builtin == builtin::JSToWasmWrapper
            || self.state.builtin == builtin::JSToWasmHandleReturns
            || self.state.builtin == builtin::WasmToJsWrapperCSA
            || BuiltinLookup::is_wasm_builtin_id(self.state.builtin);
        let centry = Builtins::RuntimeCEntry(result_size, switch_to_the_central_stack);
        let centry_code = self.heap_constant_no_hole(self.isolate().builtins().code_handle(centry));
        // DCHECK_GE(kMaxNumArgs, args.size());
        let argc = args.size() as i32;
        let call_descriptor = Linkage::get_runtime_call_descriptor(
            self.zone(),
            function,
            argc,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            LazyDeoptOnThrow::new(false),
        );
        let ref_ = self.external_constant(ExternalReference::create_function_id(function));
        rt::local!(inputs = NodeArray::<10>::construct());
        (*inputs).add(centry_code.to_node_ptr());
        for arg in rt::each(args.begin(), args.end()) {
            (*inputs).add(arg.to_node_ptr());
        }
        (*inputs).add(ref_.to_node_ptr());
        (*inputs).add(arity.to_node_ptr());
        (*inputs).add(context.to_node_ptr());
        self.raw_assembler().tail_call_n(call_descriptor, inputs.size(), inputs.data());
    }

    /// LINT.IfChange
    pub unsafe fn call_stub_n(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        rt::dcheck!(matches!(call_mode, StubCallMode::CallCodeObject | StubCallMode::CallBuiltinPointer));
        // implicit nodes are target and optionally context.
        let implicit_nodes: i32 = if descriptor.has_context_parameter() { 2 } else { 1 };
        rt::dcheck!(implicit_nodes <= input_count);
        let argc = input_count.wrapping_sub(implicit_nodes);
        // DCHECK(IsValidArgumentCountFor(descriptor, argc));
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count = argc.wrapping_sub(descriptor.get_register_parameter_count());
        rt::dcheck!(descriptor.get_stack_parameter_count() <= stack_parameter_count);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            descriptor,
            stack_parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            call_mode,
        );
        self.call_prologue();
        let return_value = self.raw_assembler().call_n(call_descriptor, input_count, inputs);
        self.handle_exception(return_value);
        self.call_epilogue();
        return_value
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    pub unsafe fn tail_call_stub_impl(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Code>,
        context: TNode<Object>,
        args: initializer_list<Ptr<Node>>,
    ) {
        // DCHECK_GE(kMaxNumArgs, args.size());
        // DCHECK(IsValidArgumentCountFor(descriptor, args.size()));
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            descriptor,
            descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        rt::local!(inputs = NodeArray::<13>::construct());
        (*inputs).add(target.to_node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            (*inputs).add(arg);
        }
        if descriptor.has_context_parameter() {
            (*inputs).add(context.to_node_ptr());
        }
        self.raw_assembler().tail_call_n(call_descriptor, inputs.size(), inputs.data());
    }

    pub unsafe fn call_stub_r_impl(
        &self,
        call_mode: StubCallMode,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        args: initializer_list<Ptr<Node>>,
    ) -> Ptr<Node> {
        rt::dcheck!(matches!(call_mode, StubCallMode::CallCodeObject | StubCallMode::CallBuiltinPointer));
        // DCHECK(IsValidArgumentCountFor(descriptor, args.size()));
        // DCHECK_GE(kMaxNumArgs, args.size());
        rt::local!(inputs = NodeArray::<12>::construct());
        (*inputs).add(target.to_node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            (*inputs).add(arg);
        }
        if descriptor.has_context_parameter() {
            (*inputs).add(context.to_node_ptr());
        }
        self.call_stub_n(call_mode, descriptor, inputs.size(), inputs.data())
    }

    /// LINT.IfChange
    pub unsafe fn call_js_stub_impl(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<Object>,
        context: TNode<Object>,
        function: TNode<Object>,
        new_target: optional_3<TNode<Object>>,
        arity: TNode<Int32T>,
        dispatch_handle: optional_3<TNode<JSDispatchHandleT>>,
        args: initializer_list<Ptr<Node>>,
    ) -> Ptr<Node> {
        // DCHECK_GE(kMaxNumArgs, args.size());
        rt::local!(inputs = NodeArray::<16>::construct());
        (*inputs).add(target.to_node_ptr());
        (*inputs).add(function.to_node_ptr());
        if new_target.to_bool() {
            (*inputs).add(new_target.deref_mut_2().to_node_ptr());
        }
        (*inputs).add(arity.to_node_ptr());
        if dispatch_handle.to_bool() {
            (*inputs).add(dispatch_handle.deref_mut_2().to_node_ptr());
        }
        for arg in rt::values(args.begin(), args.end()) {
            (*inputs).add(arg);
        }
        // Context argument is implicit so isn't counted.
        // DCHECK(IsValidArgumentCountFor(descriptor, inputs.size()));
        if descriptor.has_context_parameter() {
            (*inputs).add(context.to_node_ptr());
        }
        self.call_stub_n(StubCallMode::CallCodeObject, descriptor, inputs.size(), inputs.data())
    }

    // LINT.ThenChange(/src/codegen/turboshaft-builtins-assembler-inl.h)

    /// Calls {function} as a tail call, by one of the JS Call builtins. So
    /// {function} returns to the caller of this builtin.
    pub unsafe fn tail_call_js(
        &self,
        builtin: Builtin,
        context: TNode<Context>,
        function: TNode<Object>,
        receiver: TNode<Object>,
        args: initializer_list<TNode<Object>>,
    ) {
        // DCHECK(Builtins::IsAnyCall(builtin));
        let callable = Builtins::CallableFor(self.isolate(), builtin);
        let argc = args.size() as i32;
        let stack_parameter_count = argc.wrapping_add(1); // With the receiver.
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            Ptr::to(&mut callable.descriptor()),
            stack_parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        // DCHECK_GE(kMaxNumArgs, args.size());
        rt::local!(inputs = NodeArray::<7>::construct());
        (*inputs).add(self.heap_constant_no_hole(callable.code()).to_node_ptr());
        (*inputs).add(function.to_node_ptr());
        (*inputs).add(self.int32_constant(js_parameter_count(argc)).to_node_ptr());
        (*inputs).add(receiver.to_node_ptr());
        for arg in rt::values(args.begin(), args.end()) {
            (*inputs).add(arg.to_node_ptr());
        }
        (*inputs).add(context.to_node_ptr());
        self.raw_assembler().tail_call_n(call_descriptor, inputs.size(), inputs.data());
    }

    pub unsafe fn tail_call_stub_then_bytecode_dispatch_impl(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: Ptr<Node>,
        context: Ptr<Node>,
        args: initializer_list<Ptr<Node>>,
    ) {
        // DCHECK_GE(kMaxNumArgs, args.size());
        // DCHECK(IsValidArgumentCountFor(descriptor, args.size()));
        let argc = args.size() as i32;
        // Extra arguments not mentioned in the descriptor are passed on the stack.
        let stack_parameter_count = argc.wrapping_sub(descriptor.get_register_parameter_count());
        rt::dcheck!(descriptor.get_stack_parameter_count() <= stack_parameter_count);
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            descriptor,
            stack_parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        rt::local!(inputs = NodeArray::<8>::construct());
        (*inputs).add(target);
        for arg in rt::values(args.begin(), args.end()) {
            (*inputs).add(arg);
        }
        (*inputs).add(context);
        self.raw_assembler().tail_call_n(call_descriptor, inputs.size(), inputs.data());
    }

    pub unsafe fn tail_call_bytecode_dispatch(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: TNode<RawPtrT>,
        args: TNode<Object>,
        args_2: TNode<IntPtrT>,
        args_3: TNode<BytecodeArray>,
        args_4: TNode<ExternalReference>,
    ) {
        // DCHECK_EQ(descriptor.GetParameterCount(), sizeof...(args));
        let call_descriptor = Linkage::get_bytecode_dispatch_call_descriptor(
            self.zone(),
            descriptor,
            descriptor.get_stack_parameter_count(),
        );
        let mut nodes: [Ptr<Node>; 5] = [
            target.to_node_ptr(),
            args.to_node_ptr(),
            args_2.to_node_ptr(),
            args_3.to_node_ptr(),
            args_4.to_node_ptr(),
        ];
        check_eq_2!(
            descriptor.get_parameter_count().wrapping_add(1),
            arraysize!(nodes),
            c"descriptor.GetParameterCount() + 1 == (sizeof(ArraySizeHelper(nodes)))"
        );
        self.raw_assembler().tail_call_n(call_descriptor, arraysize_2!(nodes), nodes.p().cast());
    }

    /// Tailcalls to the given code object with js_call linkage. The JS arguments
    /// (including receiver) are supposed to be already on the stack.
    /// This is a building block for implementing trampoline stubs that are
    /// installed instead of code objects with js_call linkage.
    /// Note that no arguments adaption is going on here - all the JavaScript
    /// arguments are left on the stack unmodified. Therefore, this tail call can
    /// only be used after arguments adaptation has been performed already.
    pub unsafe fn tail_call_js_code(
        &self,
        code: TNode<Code>,
        context: TNode<Context>,
        function: TNode<JSFunction>,
        new_target: TNode<Object>,
        arg_count: TNode<Int32T>,
        dispatch_handle: TNode<JSDispatchHandleT>,
    ) {
        let descriptor = JSTrampolineDescriptor::new();
        let call_descriptor = Linkage::get_stub_call_descriptor(
            self.zone(),
            descriptor.base.base.base.p(),
            StaticCallInterfaceDescriptor::<JSTrampolineDescriptor>::get_stack_parameter_count::<
                4,
                FirstInvalidRegisterHelper<4, 1>,
                FirstInvalidRegisterHelper<4, 2>,
                2,
                FirstInvalidRegisterHelper<4, 3>,
                3,
                FirstInvalidRegisterHelper_2<4>,
                4,
                (),
                0,
                (),
                0,
                JSTrampolineDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::FixedTargetRegister),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        );
        let mut nodes: [Ptr<Node>; 6] = [
            code.to_node_ptr(),
            function.to_node_ptr(),
            new_target.to_node_ptr(),
            arg_count.to_node_ptr(),
            dispatch_handle.to_node_ptr(),
            context.to_node_ptr(),
        ];
        // + 2 for code and context.
        check_eq_2!(
            StaticCallInterfaceDescriptor::<JSTrampolineDescriptor>::get_parameter_count().wrapping_add(2),
            arraysize!(nodes),
            c"descriptor.GetParameterCount() + 2 == (sizeof(ArraySizeHelper(nodes)))"
        );
        self.raw_assembler().tail_call_n(call_descriptor, arraysize_2!(nodes), nodes.p().cast());
    }

    pub unsafe fn call_c_function_n(
        &self,
        signature: Ptr<MachineSignature>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            self.zone(),
            signature,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        self.raw_assembler().call_n(call_descriptor, input_count, inputs)
    }

    pub unsafe fn call_c_function_with_args(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
        args: initializer_list<pair<MachineType, Ptr<Node>>>,
    ) -> Ptr<Node> {
        self.raw_assembler().call_c_function_with_args(function, return_type, args)
    }

    pub unsafe fn call_c_function_without_function_descriptor(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        args: initializer_list<pair<MachineType, Ptr<Node>>>,
    ) -> Ptr<Node> {
        self.raw_assembler().call_c_function_without_function_descriptor(function, return_type, args)
    }

    // DCHECK(return_type.LessThanOrEqualPointerSize());
    pub unsafe fn call_c_function_with_caller_saved_registers(
        &self,
        function: Ptr<Node>,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        args: initializer_list<pair<MachineType, Ptr<Node>>>,
    ) -> Ptr<Node> {
        self.raw_assembler().call_c_function_with_caller_saved_registers(function, return_type, mode, args)
    }

    pub unsafe fn goto(&self, label: Ptr<CodeAssemblerLabel>) {
        label.merge_variables();
        self.raw_assembler().goto(label.label);
    }

    pub unsafe fn goto_if(
        &self,
        condition: TNode<IntegralT>,
        true_label: Ptr<CodeAssemblerLabel>,
        goto_hint: GotoHint,
    ) {
        rt::object!(false_label = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        let mut branch_hint = BranchHint::None;
        if matches!(goto_hint, GotoHint::Label) {
            branch_hint = BranchHint::True;
        } else if matches!(goto_hint, GotoHint::Fallthrough) {
            branch_hint = BranchHint::False;
        }
        self.branch_integral_t(condition, true_label, false_label, branch_hint);
        self.bind(false_label);
    }

    pub unsafe fn goto_if_not(
        &self,
        condition: TNode<IntegralT>,
        false_label: Ptr<CodeAssemblerLabel>,
        goto_hint: GotoHint,
    ) {
        rt::object!(true_label = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        let mut branch_hint = BranchHint::None;
        if matches!(goto_hint, GotoHint::Label) {
            branch_hint = BranchHint::False;
        } else if matches!(goto_hint, GotoHint::Fallthrough) {
            branch_hint = BranchHint::True;
        }
        self.branch_integral_t(condition, true_label, false_label, branch_hint);
        self.bind(true_label);
    }

    pub unsafe fn branch_integral_t(
        &self,
        condition: TNode<IntegralT>,
        true_label: Ptr<CodeAssemblerLabel>,
        false_label: Ptr<CodeAssemblerLabel>,
        branch_hint: BranchHint,
    ) {
        let mut constant: i32 = 0;
        if self.try_to_int32_constant(condition, constant.p()) {
            if (true_label.is_used() || true_label.is_bound()) && (false_label.is_used() || false_label.is_bound()) {
                self.goto(if constant != 0 { true_label } else { false_label });
                return;
            }
        }
        true_label.merge_variables();
        false_label.merge_variables();
        self.raw_assembler().branch(condition.to_node_ptr(), true_label.label, false_label.label, branch_hint);
    }

    pub unsafe fn branch(&self, condition: TNode<BoolT>, true_body: Ptr<function_6>, false_body: Ptr<function_6>) {
        let mut constant: i32 = 0;
        if self.try_to_int32_constant(TNode::from_t_node(condition), constant.p()) {
            if constant != 0 {
                true_body.call();
            } else {
                false_body.call();
            }
            return;
        }
        rt::object!(vtrue = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(vfalse = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), vtrue, vfalse, BranchHint::None);
        self.bind(vtrue);
        true_body.call();
        self.bind(vfalse);
        false_body.call();
    }

    pub unsafe fn branch_code_assembler_label(
        &self,
        condition: TNode<BoolT>,
        true_label: Ptr<CodeAssemblerLabel>,
        false_body: Ptr<function_6>,
    ) {
        let mut constant: i32 = 0;
        if self.try_to_int32_constant(TNode::from_t_node(condition), constant.p()) {
            if constant != 0 {
                self.goto(true_label);
            } else {
                false_body.call();
            }
            return;
        }
        rt::object!(vfalse = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), true_label, vfalse, BranchHint::None);
        self.bind(vfalse);
        false_body.call();
    }

    pub unsafe fn branch_code_assembler_label_fn(
        &self,
        condition: TNode<BoolT>,
        true_body: Ptr<function_6>,
        false_label: Ptr<CodeAssemblerLabel>,
    ) {
        let mut constant: i32 = 0;
        if self.try_to_int32_constant(TNode::from_t_node(condition), constant.p()) {
            if constant != 0 {
                true_body.call();
            } else {
                self.goto(false_label);
            }
            return;
        }
        rt::object!(vtrue = CodeAssemblerLabel::construct(self.p(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), vtrue, false_label, BranchHint::None);
        self.bind(vtrue);
        true_body.call();
    }

    pub unsafe fn switch_i32(
        &self,
        index: Ptr<Node>,
        default_label: Ptr<CodeAssemblerLabel>,
        case_values: Ptr<i32>,
        case_labels: Ptr<Ptr<CodeAssemblerLabel>>,
        case_count: usize,
    ) {
        let labels = self.zone().allocate_array::<Ptr<RawMachineLabel>>(case_count);
        for i in 0..case_count {
            *labels.add(i).m() = (*case_labels.add(i)).label;
            (*case_labels.add(i)).merge_variables();
        }
        default_label.merge_variables();
        self.raw_assembler().switch(index, default_label.label, case_values, labels, case_count);
    }

    pub unsafe fn switch(
        &self,
        index: Ptr<Node>,
        default_label: Ptr<CodeAssemblerLabel>,
        cases: Ptr<initializer_list<pair<InstanceType, Ptr<CodeAssemblerLabel>>>>,
    ) {
        let case_count = cases.size();
        let labels = self.zone().allocate_array::<Ptr<RawMachineLabel>>(case_count);
        let mut i: usize = 0;
        rt::object!(SmallVector<i32, 8>, case_values = <SmallVector<i32, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(case_count, rt::zeroed!(allocator<i32>)));
        for at_1 in rt::each(cases.begin(), cases.end()) {
            let pair { first: value, second: label } = *at_1;
            *labels.add(i).m() = label.label;
            label.merge_variables();
            *case_values.index_mut(i).m() = value as i32;
            i = i.wrapping_add(1);
        }
        default_label.merge_variables();
        self.raw_assembler().switch(index, default_label.label, case_values.data_mut(), labels, case_count);
    }

    pub unsafe fn unaligned_load_supported(&self, rep: MachineRepresentation) -> bool {
        self.raw_assembler().machine().unaligned_load_supported(rep)
    }

    pub unsafe fn unaligned_store_supported(&self, rep: MachineRepresentation) -> bool {
        self.raw_assembler().machine().unaligned_store_supported(rep)
    }

    /// RawMachineAssembler delegate helpers:
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.raw_assembler().isolate() }

    /// Helpers which delegate to RawMachineAssembler.
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate().factory() }

    pub unsafe fn zone(&self) -> Ptr<Zone> { self.raw_assembler().zone() }

    pub unsafe fn is_exception_handler_active(&self) -> bool { !self.state.exception_handler_labels.empty() }

    pub unsafe fn raw_assembler(&self) -> Ptr<RawMachineAssembler> { self.state.raw_assembler.get() }

    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.state.jsgraph }
}

/// The core implementation of Variable is stored through an indirection so
/// that it can outlive the often block-scoped Variable declarations. This is
/// needed to ensure that variable binding and merging through phis can
/// properly be verified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerVariableImpl {
    pub value: Ptr<Node>,
    pub rep: MachineRepresentation,
    pub var_id: u32,
}

impl CodeAssemblerVariableImpl {
    #[inline]
    pub unsafe fn new(rep: MachineRepresentation, id: u32) -> Self { Self { value: Ptr::null(), rep, var_id: id } }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.var_id < other.var_id }
}

impl ImplComparator {
    pub unsafe fn call(&self, a: Ptr<CodeAssemblerVariableImpl>, b: Ptr<CodeAssemblerVariableImpl>) -> bool {
        (*a).lt(*b)
    }
}

impl CodeAssemblerVariable {
    pub unsafe fn construct(&self, assembler: Ptr<CodeAssembler>, rep: MachineRepresentation) {
        self.m().impl_ =
            assembler.zone().make(CodeAssemblerVariableImpl::new(rep, assembler.state().next_variable_id()));
        self.m().state = assembler.state();
        SetCodeAssemblerVariableImpl::insert_copy(&self.state.variables, self.impl_.p());
    }

    pub unsafe fn construct_with_initial_value(
        &self,
        assembler: Ptr<CodeAssembler>,
        rep: MachineRepresentation,
        initial_value: Ptr<Node>,
    ) {
        self.construct(assembler, rep);
        self.bind(initial_value);
    }

    pub unsafe fn destroy(&self) { SetCodeAssemblerVariableImpl::erase_value(&self.state.variables, self.impl_.p()); }

    pub unsafe fn bind(&self, value: Ptr<Node>) { self.impl_.m().value = value; }

    pub unsafe fn value(&self) -> Ptr<Node> { self.impl_.value }

    pub unsafe fn rep(&self) -> MachineRepresentation { self.impl_.rep }

    pub unsafe fn is_bound(&self) -> bool { !self.impl_.value.is_null() }
}

pub unsafe fn print_code_assembler_variable_impl(
    os: Ptr<ostream>,
    impl_: Ptr<CodeAssemblerVariableImpl>,
) -> Ptr<ostream> {
    os
}

pub unsafe fn print_code_assembler_variable(os: Ptr<ostream>, variable: Ptr<CodeAssemblerVariable>) -> Ptr<ostream> {
    os
}

impl CodeAssemblerLabel {
    pub unsafe fn construct_with_vars_count(
        &self,
        assembler: Ptr<CodeAssembler>,
        vars_count: usize,
        vars: Ptr<Ptr<CodeAssemblerVariable>>,
        type_: CodeAssemblerLabelType,
    ) {
        self.m().bound = false;
        self.m().merge_count = 0;
        self.m().state = assembler.state();
        self.m().label = Ptr::null();
        self.variable_phis.construct();
        self.variable_merges.construct();
        self.m().label =
            assembler.zone().make(RawMachineLabel::new(if matches!(type_, CodeAssemblerLabelType::Deferred) {
                RawMachineLabelType::Deferred
            } else {
                RawMachineLabelType::NonDeferred
            }));
        for i in 0..vars_count {
            *self.variable_phis.index_copy_code_assembler_variable_impl((*vars.add(i)).impl_.p()).m() = Ptr::null();
        }
    }

    pub unsafe fn destroy(&self) {
        self.label.destroy();
        self.variable_merges.destroy();
        self.variable_phis.destroy_3::<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>();
    }

    pub unsafe fn merge_variables(&self) {
        self.m().merge_count = self.merge_count.wrapping_add(1);
        let begin = SetCodeAssemblerVariableImpl::begin_mut(&self.state.variables);
        let end = SetCodeAssemblerVariableImpl::end_mut(&self.state.variables);
        while ne_tree_const_iterator(begin, end) {
            let var = *begin.deref();
            let mut count: usize = 0;
            let node = var.value;
            if !node.is_null() {
                let i = self.variable_merges.find_mut(var.p());
                if ne(i, self.variable_merges.end_mut()) {
                    i.arrow().second.push_back_copy(node);
                    count = i.arrow().second.size();
                } else {
                    count = 1;
                    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, t = vector::with_n_and_value_2(1, node.p()));
                    self.variable_merges.index_copy(var.p()).assign_move(t.p());
                }
            }
            // If the following asserts, then you've jumped to a label without a bound
            // variable along that path that expects to merge its value into a phi.
            // This can also occur if a label is bound that is never jumped to.
            // DCHECK(variable_phis.find(var) == variable_phis.end() || count == merge_count);
            // If the label is already bound, we already know the set of variables to
            // merge and phi nodes have already been created.
            if self.bound {
                let phi = self.variable_phis.find_mut(var.p());
                if ne(phi, self.variable_phis.end_mut()) {
                    // DCHECK_NOT_NULL(phi->second);
                    self.state.raw_assembler.append_phi_input(phi.arrow().second, node);
                } else {
                    let i = self.variable_merges.find_mut(var.p());
                    ne(i, self.variable_merges.end_mut());
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn bind(&self) {
        rt::dcheck!(!self.bound);
        self.state.raw_assembler.bind(self.label);
        self.update_variables_after_bind();
    }

    pub unsafe fn update_variables_after_bind(&self) {
        // Make sure that all variables that have changed along any path up to this
        // point are marked as merge variables.
        let begin = SetCodeAssemblerVariableImpl::begin_mut(&self.state.variables);
        let end = SetCodeAssemblerVariableImpl::end_mut(&self.state.variables);
        while ne_tree_const_iterator(begin, end) {
            let var = *begin.deref();
            let mut shared_value: Ptr<Node> = Ptr::null();
            let i = self.variable_merges.find_mut(var.p());
            if ne(i, self.variable_merges.end_mut()) {
                let range = i.arrow().second.p();
                for value in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    rt::dcheck!(!value.is_null());
                    if value != shared_value {
                        if shared_value.is_null() {
                            shared_value = value;
                        } else {
                            *self.variable_phis.index_copy_code_assembler_variable_impl(var.p()).m() = Ptr::null();
                        }
                    }
                }
            }
            begin.inc();
        }
        let begin_2 = self.variable_phis.begin_mut();
        let end_2 = self.variable_phis.end_mut();
        while ne(begin_2, end_2) {
            let var = *begin_2.deref();
            let var_impl = var.first;
            let i = self.variable_merges.find_mut(var_impl.p());
            let phi =
                self.state.raw_assembler.phi_i32(var.first.rep, self.merge_count as i32, i.arrow().second.index_mut(0));
            *self.variable_phis.index_copy_code_assembler_variable_impl(var_impl.p()).m() = phi;
            begin_2.inc();
        }
        // Bind all variables to a merge phi, the common value along all paths or
        // null.
        let begin_3 = SetCodeAssemblerVariableImpl::begin_mut(&self.state.variables);
        let end_3 = SetCodeAssemblerVariableImpl::end_mut(&self.state.variables);
        while ne_tree_const_iterator(begin_3, end_3) {
            let var = *begin_3.deref();
            let i = self.variable_phis.find_mut(var.p());
            if ne(i, self.variable_phis.end_mut()) {
                var.m().value = i.arrow().second;
            } else {
                let j = self.variable_merges.find_mut(var.p());
                if ne(j, self.variable_merges.end_mut()) && j.arrow().second.size() == self.merge_count {
                    var.m().value = *j.arrow().second.back_mut();
                } else {
                    var.m().value = Ptr::null();
                }
            }
            begin_3.inc();
        }
        self.m().bound = true;
    }
}

impl CodeAssemblerParameterizedLabelBase {
    pub unsafe fn add_inputs(&self, inputs: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>) {
        if !self.phi_nodes.empty() {
            // DCHECK_EQ(inputs.size(), phi_nodes.size());
            let mut i: usize = 0;
            while i < inputs.size() {
                'next: {
                    // We use {nullptr} as a sentinel for an uninitialized value.
                    if (*self.phi_nodes.index_mut(i)).is_null() {
                        break 'next;
                    }
                    self.state.raw_assembler.append_phi_input(*self.phi_nodes.index_mut(i), *inputs.index_mut(i));
                }
                i += 1;
            }
        } else {
            // DCHECK_EQ(inputs.size(), phi_inputs.size());
            let mut i: usize = 0;
            while i < inputs.size() {
                self.phi_inputs.index_mut(i).push_back_copy(*inputs.index_mut(i));
                i += 1;
            }
        }
    }

    pub unsafe fn create_phi(
        &self,
        rep: MachineRepresentation,
        inputs: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
    ) -> Ptr<Node> {
        for input in rt::values(inputs.begin().__i, inputs.end().__i) {
            // We use {nullptr} as a sentinel for an uninitialized value. We must not
            // create phi nodes for these.
            if input.is_null() {
                return Ptr::null();
            }
        }
        self.state.raw_assembler.phi_i32(rep, inputs.size() as i32, inputs.front())
    }

    pub unsafe fn create_phis(
        &self,
        representations: Ptr<vector<MachineRepresentation, allocator<MachineRepresentation>>>,
    ) -> Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>> {
        rt::dcheck!(self.is_used());
        // DCHECK(phi_nodes.empty());
        self.phi_nodes.reserve(self.phi_inputs.size());
        // DCHECK_EQ(representations.size(), phi_inputs.size());
        let mut i: usize = 0;
        while i < self.phi_inputs.size() {
            self.phi_nodes.push_back_move(self.create_phi(*representations.index_mut(i), self.phi_inputs.index_mut(i)));
            i += 1;
        }
        self.phi_nodes.p()
    }
}

impl CodeAssemblerState {
    pub unsafe fn push_exception_handler(&self, label: Ptr<CodeAssemblerExceptionHandlerLabel>) {
        self.exception_handler_labels.push_back_copy(label);
    }

    pub unsafe fn pop_exception_handler(&self) { self.exception_handler_labels.pop_back(); }
}

impl ScopedExceptionHandler {
    pub unsafe fn construct(&self, assembler: Ptr<CodeAssembler>, label: Ptr<CodeAssemblerExceptionHandlerLabel>) {
        self.m().has_handler = !label.is_null();
        self.m().assembler = assembler;
        self.m().compatibility_label = Ptr::null();
        self.m().label =
            unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::new();
        self.m().exception = Ptr::null();
        if self.has_handler {
            self.assembler.state().push_exception_handler(label);
        }
    }

    /// Use this constructor for compatability/ports of old CSA code only. New code
    /// should use the CodeAssemblerExceptionHandlerLabel version.
    pub unsafe fn construct_code_assembler_label(
        &self,
        assembler: Ptr<CodeAssembler>,
        label: Ptr<CodeAssemblerLabel>,
        exception: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) {
        self.m().has_handler = !label.is_null();
        self.m().assembler = assembler;
        self.m().compatibility_label = label;
        self.m().label =
            unique_ptr::<CodeAssemblerExceptionHandlerLabel, default_delete<CodeAssemblerExceptionHandlerLabel>>::new();
        self.m().exception = exception;
        if self.has_handler {
            self.label.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_code_assembler_exception_handler_label(
                    assembler,
                    CodeAssemblerLabelType::Deferred,
                ))
                .0,
            ));
            self.assembler.state().push_exception_handler(self.label.get());
        }
    }

    pub unsafe fn destroy(&self) {
        if self.has_handler {
            self.assembler.state().pop_exception_handler();
        }
        if self.label.to_bool() && self.label.is_used() {
            rt::object!(skip = CodeAssemblerLabel::construct(self.assembler, CodeAssemblerLabelType::NonDeferred));
            let inside_block = self.assembler.state().inside_block();
            if inside_block {
                self.assembler.goto(skip);
            }
            let mut e = TNode::<JSAny>::new();
            self.assembler.bind_code_assembler_exception_handler_label(self.label.get(), e.p());
            if !self.exception.is_null() {
                self.exception.assign(TNode::<Object>::from_t_node_js_any(e));
            }
            self.assembler.goto(self.compatibility_label);
            if inside_block {
                self.assembler.bind(skip);
            }
        }
        self.label.destroy::<(), (), (), ()>();
    }
}
