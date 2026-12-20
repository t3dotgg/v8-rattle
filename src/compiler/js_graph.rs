// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-graph.cc, src/compiler/js-graph.h

use crate::builtin_definitions::builtin;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::code_factory::CodeFactory;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{TNode, TNode_Number, UntaggedT};
use crate::src::common::globals::{ArgvMode, argv_mode};
use crate::src::compiler::common_node_cache::CommonNodeCache;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::heap_refs::{HeapNumberRef, HeapObjectRef, ObjectRef, StringRef, hole_type, oddball_type};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{
    HashTableHole, Hole, OptimizedOut, PromiseHole, PropertyCellHole, StaleRegister, TdzHole, TheHole,
    UninitializedHole,
};
use crate::src::objects::map::Map;
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::oddball_predicates::{IsAnyHole_Tagged_HeapObject, IsTrue};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl JSGraph {
    /// CEntryStubs are cached depending on the result size and other flags.
    pub unsafe fn CEntryStubConstant(
        this: *mut Self,
        result_size: i32,
        argv_mode: ArgvMode,
        builtin_exit_frame: bool,
    ) -> *mut Node {
        if argv_mode == argv_mode::kStack {
            if !builtin_exit_frame {
                let ptr: *mut *mut Node = if result_size == 1 {
                    &raw mut (*this).CEntryStub1Constant_
                } else if result_size == 2 {
                    &raw mut (*this).CEntryStub2Constant_
                } else {
                    &raw mut (*this).CEntryStub3Constant_
                };
                return if !(*ptr).is_null() {
                    *ptr
                } else {
                    *ptr = Self::HeapConstantNoHole(
                        this,
                        Handle::<HeapObject>::new_T_172::<Code>(CodeFactory::CEntry(
                            Self::isolate(this),
                            result_size,
                            argv_mode,
                            builtin_exit_frame,
                            false,
                        )),
                    );
                    *ptr
                };
            }
            let ptr: *mut *mut Node = if builtin_exit_frame {
                &raw mut (*this).CEntryStub1WithBuiltinExitFrameConstant_
            } else {
                &raw mut (*this).CEntryStub1Constant_
            };
            return if !(*ptr).is_null() {
                *ptr
            } else {
                *ptr = Self::HeapConstantNoHole(
                    this,
                    Handle::<HeapObject>::new_T_172::<Code>(CodeFactory::CEntry(
                        Self::isolate(this),
                        result_size,
                        argv_mode,
                        builtin_exit_frame,
                        false,
                    )),
                );
                *ptr
            };
        }
        Self::HeapConstantNoHole(
            this,
            Handle::<HeapObject>::new_T_172::<Code>(CodeFactory::CEntry(
                Self::isolate(this),
                result_size,
                argv_mode,
                builtin_exit_frame,
                false,
            )),
        )
    }

    /// Creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    /// Checks that we do not emit a Hole value, use this whenever possible.
    pub unsafe fn ConstantNoHole_ObjectRef(
        this: *mut Self,
        mut ref_: ObjectRef,
        broker: *mut JSHeapBroker,
    ) -> *mut Node {
        // This CHECK is security critical, we should never observe a hole
        // here.  Please do not remove this! (crbug.com/1486789)
        rt::check!(
            ObjectRef::IsSmi(&raw const ref_)
                || ObjectRef::IsHeapNumber(&raw const ref_)
                || ObjectRef::HoleType(&raw const ref_) == hole_type::kNone,
            V8_Fatal,
            c"ref.IsSmi() || ref.IsHeapNumber() || ref.HoleType() == HoleType::kNone"
        );
        if ObjectRef::IsString(&raw const ref_) {
            ref_ = StringRef::UnpackIfThin(&mut ObjectRef::AsString(&raw const ref_), broker).base.base.base;
        }
        Self::Constant(this, ref_, broker)
    }

    /// Creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    /// Use this if you really need to emit Hole values.
    pub unsafe fn ConstantMaybeHole(this: *mut Self, ref_: ObjectRef, broker: *mut JSHeapBroker) -> *mut Node {
        Self::Constant(this, ref_, broker)
    }

    /// Internal helper that creates a Constant node of the appropriate type for
    /// the given object.  Inspect the (serialized) object and determine whether
    /// one of the canonicalized globals or a number constant should be returned.
    pub unsafe fn Constant(this: *mut Self, ref_: ObjectRef, broker: *mut JSHeapBroker) -> *mut Node {
        if ObjectRef::IsSmi(&raw const ref_) {
            return Self::ConstantNoHole(this, ObjectRef::AsSmi(&raw const ref_) as f64);
        }
        if ObjectRef::IsHeapNumber(&raw const ref_) {
            return Self::ConstantNoHole(this, HeapNumberRef::value(&ObjectRef::AsHeapNumber(&raw const ref_)));
        }
        match ObjectRef::HoleType(&raw const ref_) {
            hole_type::kNone => {}
            hole_type::kGeneric => return Self::TheHoleConstant(this).to_Node_ptr(),
            hole_type::kPropertyCellHole => return Self::PropertyCellHoleConstant(this).to_Node_ptr(),
            hole_type::kHashTableHole => return Self::HashTableHoleConstant(this).to_Node_ptr(),
            hole_type::kPromiseHole => return Self::PromiseHoleConstant(this).to_Node_ptr(),
            hole_type::kTdzHole => return Self::TdzHoleConstant(this).to_Node_ptr(),
            hole_type::kOptimizedOut => return Self::OptimizedOutConstant(this).to_Node_ptr(),
            hole_type::kStaleRegister => return Self::StaleRegisterConstant(this).to_Node_ptr(),
            hole_type::kUninitializedHole => return Self::UninitializedConstant(this).to_Node_ptr(),
            hole_type::kExceptionHole
            | hole_type::kTerminationException
            | hole_type::kArgumentsMarker
            | hole_type::kSelfReferenceMarker
            | hole_type::kBasicBlockCountersMarker => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        let oddball_type =
            HeapObjectRef::GetHeapObjectType(&ObjectRef::AsHeapObject(&raw const ref_), broker).oddball_type();
        if oddball_type == oddball_type::kUndefined {
            Self::UndefinedConstant(this).to_Node_ptr()
        } else if oddball_type == oddball_type::kNull {
            Self::NullConstant(this).to_Node_ptr()
        } else if oddball_type == oddball_type::kBoolean {
            if IsTrue(ObjectRef::object(&raw const ref_).internal_op_deref_const_2e33d()) {
                Self::TrueConstant(this).to_Node_ptr()
            } else {
                Self::FalseConstant(this).to_Node_ptr()
            }
        } else {
            Self::HeapConstantNoHole(this, HeapObjectRef::object(&ObjectRef::AsHeapObject(&raw const ref_)))
        }
    }

    /// Creates a Constant node that holds a mutable Heap Number.
    /// This is different from ConstantNoHole, which reads the double value and
    /// creates a Constant node from it.
    pub unsafe fn ConstantMutableHeapNumber(
        this: *mut Self,
        ref_: HeapNumberRef,
        broker: *mut JSHeapBroker,
    ) -> *mut Node {
        Self::HeapConstantNoHole(this, HeapObjectRef::object(&ObjectRef::AsHeapObject(&raw const ref_.base.base)))
    }

    /// Creates a NumberConstant node, usually canonicalized.
    pub unsafe fn ConstantNoHole(this: *mut Self, value: f64) -> *mut Node {
        Self::ConstantNoHole_Float64(this, Float64::FromBits(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value)))
    }

    pub unsafe fn ConstantNoHole_Float64(this: *mut Self, value: Float64) -> *mut Node {
        if value.op_eq(Float64::new_f64(0.0)) {
            return Self::ZeroConstant(this).to_Node_ptr();
        }
        if value.op_eq(Float64::new_f64(1.0)) {
            return Self::OneConstant(this).to_Node_ptr();
        }
        // Constant double values are always real double values, never sentinel
        // values.
        if Float64::is_nan(&raw const value) {
            return Self::NaNConstant(this).to_Node_ptr();
        }
        // TODO(leszeks): Make NumberConstant store Float64 too.
        Self::NumberConstant(this, Float64::get_scalar(&raw const value))
    }

    /// Internal helper to canonicalize a number constant.
    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> *mut Node {
        let loc = CommonNodeCache::FindNumberConstant(&raw mut (*this).base.cache_, value);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::NumberConstant(MachineGraph::common(this as *const MachineGraph), value),
            );
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// Checks that we don't emit hole values. Use this if possible to emit
    /// JSReceiver heap constants.
    pub unsafe fn HeapConstantNoHole(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        rt::check!(
            !IsAnyHole_Tagged_HeapObject(value.internal_op_deref_const_34859()),
            V8_Fatal,
            c"!IsAnyHole(*value)"
        );
        let loc = CommonNodeCache::FindHeapConstant(&raw mut (*this).base.cache_, value);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::HeapConstant(
                    MachineGraph::common(this as *const MachineGraph),
                    &raw const value,
                ),
            );
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// This can be used whenever we might need to emit a hole value or a
    /// JSReceiver. Use this cautiously only if you really need it.
    pub unsafe fn HeapConstantMaybeHole(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        let loc = CommonNodeCache::FindHeapConstant(&raw mut (*this).base.cache_, value);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::HeapConstant(
                    MachineGraph::common(this as *const MachineGraph),
                    &raw const value,
                ),
            );
        }
        *loc
    }

    /// Creates a HeapConstant node, possibly canonicalized.
    /// This is only used to emit hole values. Use this if you are sure that you
    /// only emit a Hole value.
    pub unsafe fn HeapConstantHole(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        let loc = CommonNodeCache::FindHeapConstant(&raw mut (*this).base.cache_, value);
        if (*loc).is_null() {
            *loc = TFGraph::NewNode(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::HeapConstant(
                    MachineGraph::common(this as *const MachineGraph),
                    &raw const value,
                ),
            );
        }
        *loc
    }

    /// Createas a TrustedHeapConstant node.
    /// This is similar to HeapConstant, but for constants that live in trusted
    /// space (having a different cage base) and therefore shouldn't be compressed.
    pub unsafe fn TrustedHeapConstant(this: *mut Self, value: Handle<HeapObject>) -> *mut Node {
        // TODO(pthier): Consider also caching trusted constants. Right now they are
        // only used for RegExp data as part of RegExp literals and it should be
        // uncommon for the same literal to appear multiple times.
        TFGraph::NewNode(
            MachineGraph::graph(this as *const MachineGraph),
            CommonOperatorBuilder::TrustedHeapConstant(
                MachineGraph::common(this as *const MachineGraph),
                &raw const value,
            ),
        )
    }

    /// Adds all the cached nodes to the given list.
    pub unsafe fn GetCachedNodes(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) {
        CommonNodeCache::GetCachedNodes(&raw mut (*this).base.cache_, nodes);
        if !(*this).AllocateInYoungGenerationStubConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).AllocateInYoungGenerationStubConstant_,
            );
        }
        if !(*this).AllocateInOldGenerationStubConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).AllocateInOldGenerationStubConstant_,
            );
        }
        if !(*this).WasmAllocateInYoungGenerationStubConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).WasmAllocateInYoungGenerationStubConstant_,
            );
        }
        if !(*this).WasmAllocateInOldGenerationStubConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).WasmAllocateInOldGenerationStubConstant_,
            );
        }
        if !(*this).ArrayConstructorStubConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).ArrayConstructorStubConstant_,
            );
        }
        if !(*this).BigIntMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).BigIntMapConstant_);
        }
        if !(*this).BooleanMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).BooleanMapConstant_);
        }
        if !(*this).ToNumberBuiltinConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).ToNumberBuiltinConstant_);
        }
        if !(*this).PlainPrimitiveToNumberBuiltinConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).PlainPrimitiveToNumberBuiltinConstant_,
            );
        }
        if !(*this).EmptyFixedArrayConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).EmptyFixedArrayConstant_);
        }
        if !(*this).EmptyStringConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).EmptyStringConstant_);
        }
        if !(*this).FixedArrayMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).FixedArrayMapConstant_);
        }
        if !(*this).PropertyArrayMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).PropertyArrayMapConstant_);
        }
        if !(*this).FixedDoubleArrayMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).FixedDoubleArrayMapConstant_);
        }
        if !(*this).WeakFixedArrayMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).WeakFixedArrayMapConstant_);
        }
        if !(*this).HeapNumberMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).HeapNumberMapConstant_);
        }
        if !(*this).UndefinedConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).UndefinedConstant_);
        }
        if !(*this).TheHoleConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).TheHoleConstant_);
        }
        if !(*this).PropertyCellHoleConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).PropertyCellHoleConstant_);
        }
        if !(*this).HashTableHoleConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).HashTableHoleConstant_);
        }
        if !(*this).PromiseHoleConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).PromiseHoleConstant_);
        }
        if !(*this).TdzHoleConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).TdzHoleConstant_);
        }
        if !(*this).UninitializedConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).UninitializedConstant_);
        }
        if !(*this).OptimizedOutConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).OptimizedOutConstant_);
        }
        if !(*this).StaleRegisterConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).StaleRegisterConstant_);
        }
        if !(*this).TrueConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).TrueConstant_);
        }
        if !(*this).FalseConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).FalseConstant_);
        }
        if !(*this).NullConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).NullConstant_);
        }
        if !(*this).ZeroConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).ZeroConstant_);
        }
        if !(*this).MinusZeroConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).MinusZeroConstant_);
        }
        if !(*this).OneConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).OneConstant_);
        }
        if !(*this).MinusOneConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).MinusOneConstant_);
        }
        if !(*this).NaNConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).NaNConstant_);
        }
        if !(*this).EmptyStateValues_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).EmptyStateValues_);
        }
        if !(*this).SingleDeadTypedStateValues_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).SingleDeadTypedStateValues_);
        }
        if !(*this).ExternalObjectMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).ExternalObjectMapConstant_);
        }
        if !(*this).ContextCellMapConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).ContextCellMapConstant_);
        }
        if !(*this).CEntryStub1Constant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).CEntryStub1Constant_);
        }
        if !(*this).CEntryStub2Constant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).CEntryStub2Constant_);
        }
        if !(*this).CEntryStub3Constant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(nodes, &raw const (*this).CEntryStub3Constant_);
        }
        if !(*this).CEntryStub1WithBuiltinExitFrameConstant_.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
                nodes,
                &raw const (*this).CEntryStub1WithBuiltinExitFrameConstant_,
            );
        }
    }

    pub unsafe fn AllocateInYoungGenerationStubConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).AllocateInYoungGenerationStubConstant_.is_null() {
            (*this).AllocateInYoungGenerationStubConstant_
        } else {
            (*this).AllocateInYoungGenerationStubConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::AllocateInYoungGeneration,
                )),
            );
            (*this).AllocateInYoungGenerationStubConstant_
        })
    }

    pub unsafe fn AllocateInOldGenerationStubConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).AllocateInOldGenerationStubConstant_.is_null() {
            (*this).AllocateInOldGenerationStubConstant_
        } else {
            (*this).AllocateInOldGenerationStubConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::AllocateInOldGeneration,
                )),
            );
            (*this).AllocateInOldGenerationStubConstant_
        })
    }

    pub unsafe fn WasmAllocateInYoungGenerationStubConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).WasmAllocateInYoungGenerationStubConstant_.is_null() {
            (*this).WasmAllocateInYoungGenerationStubConstant_
        } else {
            (*this).WasmAllocateInYoungGenerationStubConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::WasmAllocateInYoungGeneration,
                )),
            );
            (*this).WasmAllocateInYoungGenerationStubConstant_
        })
    }

    pub unsafe fn WasmAllocateInOldGenerationStubConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).WasmAllocateInOldGenerationStubConstant_.is_null() {
            (*this).WasmAllocateInOldGenerationStubConstant_
        } else {
            (*this).WasmAllocateInOldGenerationStubConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::WasmAllocateInOldGeneration,
                )),
            );
            (*this).WasmAllocateInOldGenerationStubConstant_
        })
    }

    pub unsafe fn ArrayConstructorStubConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).ArrayConstructorStubConstant_.is_null() {
            (*this).ArrayConstructorStubConstant_
        } else {
            (*this).ArrayConstructorStubConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::ArrayConstructorImpl,
                )),
            );
            (*this).ArrayConstructorStubConstant_
        })
    }

    pub unsafe fn BigIntMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).BigIntMapConstant_.is_null() {
            (*this).BigIntMapConstant_
        } else {
            (*this).BigIntMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_bigint_map_37d76(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).BigIntMapConstant_
        })
    }

    pub unsafe fn BooleanMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).BooleanMapConstant_.is_null() {
            (*this).BooleanMapConstant_
        } else {
            (*this).BooleanMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_boolean_map_177c2(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).BooleanMapConstant_
        })
    }

    pub unsafe fn ToNumberBuiltinConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).ToNumberBuiltinConstant_.is_null() {
            (*this).ToNumberBuiltinConstant_
        } else {
            (*this).ToNumberBuiltinConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::ToNumber,
                )),
            );
            (*this).ToNumberBuiltinConstant_
        })
    }

    pub unsafe fn PlainPrimitiveToNumberBuiltinConstant(this: *mut Self) -> TNode<Code> {
        TNode::<Code>::UncheckedCast(if !(*this).PlainPrimitiveToNumberBuiltinConstant_.is_null() {
            (*this).PlainPrimitiveToNumberBuiltinConstant_
        } else {
            (*this).PlainPrimitiveToNumberBuiltinConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Code>(Builtins::code_handle(
                    Isolate::builtins(Self::isolate(this)),
                    builtin::PlainPrimitiveToNumber,
                )),
            );
            (*this).PlainPrimitiveToNumberBuiltinConstant_
        })
    }

    pub unsafe fn EmptyFixedArrayConstant(this: *mut Self) -> TNode<FixedArray> {
        TNode::<FixedArray>::UncheckedCast(if !(*this).EmptyFixedArrayConstant_.is_null() {
            (*this).EmptyFixedArrayConstant_
        } else {
            (*this).EmptyFixedArrayConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<FixedArray>(
                    FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).EmptyFixedArrayConstant_
        })
    }

    pub unsafe fn EmptyStringConstant(this: *mut Self) -> TNode<String_> {
        TNode::<String_>::UncheckedCast(if !(*this).EmptyStringConstant_.is_null() {
            (*this).EmptyStringConstant_
        } else {
            (*this).EmptyStringConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_empty_string_2ea47(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).EmptyStringConstant_
        })
    }

    pub unsafe fn FixedArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).FixedArrayMapConstant_.is_null() {
            (*this).FixedArrayMapConstant_
        } else {
            (*this).FixedArrayMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).FixedArrayMapConstant_
        })
    }

    pub unsafe fn PropertyArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).PropertyArrayMapConstant_.is_null() {
            (*this).PropertyArrayMapConstant_
        } else {
            (*this).PropertyArrayMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_property_array_map_d84ab(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).PropertyArrayMapConstant_
        })
    }

    pub unsafe fn FixedDoubleArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).FixedDoubleArrayMapConstant_.is_null() {
            (*this).FixedDoubleArrayMapConstant_
        } else {
            (*this).FixedDoubleArrayMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_fixed_double_array_map_4c8de(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).FixedDoubleArrayMapConstant_
        })
    }

    pub unsafe fn WeakFixedArrayMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).WeakFixedArrayMapConstant_.is_null() {
            (*this).WeakFixedArrayMapConstant_
        } else {
            (*this).WeakFixedArrayMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_weak_fixed_array_map_f38d9(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).WeakFixedArrayMapConstant_
        })
    }

    pub unsafe fn HeapNumberMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).HeapNumberMapConstant_.is_null() {
            (*this).HeapNumberMapConstant_
        } else {
            (*this).HeapNumberMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_heap_number_map_285fb(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).HeapNumberMapConstant_
        })
    }

    pub unsafe fn UndefinedConstant(this: *mut Self) -> TNode<Undefined> {
        TNode::<Undefined>::UncheckedCast(if !(*this).UndefinedConstant_.is_null() {
            (*this).UndefinedConstant_
        } else {
            (*this).UndefinedConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).UndefinedConstant_
        })
    }

    pub unsafe fn TheHoleConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).TheHoleConstant_.is_null() {
            (*this).TheHoleConstant_
        } else {
            (*this).TheHoleConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<TheHole>(FactoryBase::<Factory>::internal_the_hole_value_53af7(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).TheHoleConstant_
        })
    }

    pub unsafe fn PropertyCellHoleConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).PropertyCellHoleConstant_.is_null() {
            (*this).PropertyCellHoleConstant_
        } else {
            (*this).PropertyCellHoleConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<PropertyCellHole>(
                    FactoryBase::<Factory>::internal_property_cell_hole_value_befc0(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).PropertyCellHoleConstant_
        })
    }

    pub unsafe fn HashTableHoleConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).HashTableHoleConstant_.is_null() {
            (*this).HashTableHoleConstant_
        } else {
            (*this).HashTableHoleConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<HashTableHole>(
                    FactoryBase::<Factory>::internal_hash_table_hole_value_ee685(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).HashTableHoleConstant_
        })
    }

    pub unsafe fn PromiseHoleConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).PromiseHoleConstant_.is_null() {
            (*this).PromiseHoleConstant_
        } else {
            (*this).PromiseHoleConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<PromiseHole>(
                    FactoryBase::<Factory>::internal_promise_hole_value_874c4(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).PromiseHoleConstant_
        })
    }

    pub unsafe fn TdzHoleConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).TdzHoleConstant_.is_null() {
            (*this).TdzHoleConstant_
        } else {
            (*this).TdzHoleConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<TdzHole>(FactoryBase::<Factory>::internal_tdz_hole_value_5b974(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).TdzHoleConstant_
        })
    }

    pub unsafe fn UninitializedConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).UninitializedConstant_.is_null() {
            (*this).UninitializedConstant_
        } else {
            (*this).UninitializedConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<UninitializedHole>(
                    FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).UninitializedConstant_
        })
    }

    pub unsafe fn OptimizedOutConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).OptimizedOutConstant_.is_null() {
            (*this).OptimizedOutConstant_
        } else {
            (*this).OptimizedOutConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<OptimizedOut>(FactoryBase::<Factory>::internal_optimized_out_aef14(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).OptimizedOutConstant_
        })
    }

    pub unsafe fn StaleRegisterConstant(this: *mut Self) -> TNode<Hole> {
        TNode::<Hole>::UncheckedCast(if !(*this).StaleRegisterConstant_.is_null() {
            (*this).StaleRegisterConstant_
        } else {
            (*this).StaleRegisterConstant_ = Self::HeapConstantHole(
                this,
                Handle::<HeapObject>::new_T_172::<StaleRegister>(
                    FactoryBase::<Factory>::internal_stale_register_98bc0(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    ),
                ),
            );
            (*this).StaleRegisterConstant_
        })
    }

    pub unsafe fn TrueConstant(this: *mut Self) -> TNode<True> {
        TNode::<True>::UncheckedCast(if !(*this).TrueConstant_.is_null() {
            (*this).TrueConstant_
        } else {
            (*this).TrueConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).TrueConstant_
        })
    }

    pub unsafe fn FalseConstant(this: *mut Self) -> TNode<False> {
        TNode::<False>::UncheckedCast(if !(*this).FalseConstant_.is_null() {
            (*this).FalseConstant_
        } else {
            (*this).FalseConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).FalseConstant_
        })
    }

    pub unsafe fn NullConstant(this: *mut Self) -> TNode<Null> {
        TNode::<Null>::UncheckedCast(if !(*this).NullConstant_.is_null() {
            (*this).NullConstant_
        } else {
            (*this).NullConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).NullConstant_
        })
    }

    pub unsafe fn ZeroConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(if !(*this).ZeroConstant_.is_null() {
            (*this).ZeroConstant_
        } else {
            (*this).ZeroConstant_ = Self::NumberConstant(this, 0.0);
            (*this).ZeroConstant_
        })
    }

    pub unsafe fn MinusZeroConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(if !(*this).MinusZeroConstant_.is_null() {
            (*this).MinusZeroConstant_
        } else {
            (*this).MinusZeroConstant_ = Self::NumberConstant(this, -0.0);
            (*this).MinusZeroConstant_
        })
    }

    pub unsafe fn OneConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(if !(*this).OneConstant_.is_null() {
            (*this).OneConstant_
        } else {
            (*this).OneConstant_ = Self::NumberConstant(this, 1.0);
            (*this).OneConstant_
        })
    }

    pub unsafe fn MinusOneConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(if !(*this).MinusOneConstant_.is_null() {
            (*this).MinusOneConstant_
        } else {
            (*this).MinusOneConstant_ = Self::NumberConstant(this, -1.0);
            (*this).MinusOneConstant_
        })
    }

    pub unsafe fn NaNConstant(this: *mut Self) -> TNode_Number {
        TNode_Number::UncheckedCast(if !(*this).NaNConstant_.is_null() {
            (*this).NaNConstant_
        } else {
            (*this).NaNConstant_ = Self::NumberConstant(this, f64::NAN);
            (*this).NaNConstant_
        })
    }

    pub unsafe fn EmptyStateValues(this: *mut Self) -> TNode<UntaggedT> {
        TNode::<UntaggedT>::UncheckedCast(if !(*this).EmptyStateValues_.is_null() {
            (*this).EmptyStateValues_
        } else {
            (*this).EmptyStateValues_ = TFGraph::NewNode(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::StateValues(
                    MachineGraph::common(this as *const MachineGraph),
                    0,
                    SparseInputMask::Dense(),
                ),
            );
            (*this).EmptyStateValues_
        })
    }

    pub unsafe fn SingleDeadTypedStateValues(this: *mut Self) -> TNode<UntaggedT> {
        TNode::<UntaggedT>::UncheckedCast(if !(*this).SingleDeadTypedStateValues_.is_null() {
            (*this).SingleDeadTypedStateValues_
        } else {
            (*this).SingleDeadTypedStateValues_ = TFGraph::NewNode(
                MachineGraph::graph(this as *const MachineGraph),
                CommonOperatorBuilder::TypedStateValues(
                    MachineGraph::common(this as *const MachineGraph),
                    Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                        TFGraph::zone(MachineGraph::graph(this as *const MachineGraph)),
                        ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(
                            0,
                            TFGraph::zone(MachineGraph::graph(this as *const MachineGraph)),
                        ),
                    ),
                    SparseInputMask::new(SparseInputMask::kEndMarker << 1),
                ),
            );
            (*this).SingleDeadTypedStateValues_
        })
    }

    pub unsafe fn ExternalObjectMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).ExternalObjectMapConstant_.is_null() {
            (*this).ExternalObjectMapConstant_
        } else {
            (*this).ExternalObjectMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_external_map_cca78(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).ExternalObjectMapConstant_
        })
    }

    pub unsafe fn ContextCellMapConstant(this: *mut Self) -> TNode<Map> {
        TNode::<Map>::UncheckedCast(if !(*this).ContextCellMapConstant_.is_null() {
            (*this).ContextCellMapConstant_
        } else {
            (*this).ContextCellMapConstant_ = Self::HeapConstantNoHole(
                this,
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_context_cell_map_06705(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            (*this).ContextCellMapConstant_
        })
    }
}

/// Implements a facade on a TFGraph, enhancing the graph with JS-specific
/// notions, including various builders for operators, canonicalized global
/// constants, and various helper methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGraph {
    pub base: MachineGraph,
    pub isolate_: *mut Isolate,
    pub javascript_: *mut JSOperatorBuilder,
    pub simplified_: *mut SimplifiedOperatorBuilder,
    pub AllocateInYoungGenerationStubConstant_: *mut Node,
    pub AllocateInOldGenerationStubConstant_: *mut Node,
    pub WasmAllocateInYoungGenerationStubConstant_: *mut Node,
    pub WasmAllocateInOldGenerationStubConstant_: *mut Node,
    pub ArrayConstructorStubConstant_: *mut Node,
    pub BigIntMapConstant_: *mut Node,
    pub BooleanMapConstant_: *mut Node,
    pub ToNumberBuiltinConstant_: *mut Node,
    pub PlainPrimitiveToNumberBuiltinConstant_: *mut Node,
    pub EmptyFixedArrayConstant_: *mut Node,
    pub EmptyStringConstant_: *mut Node,
    pub FixedArrayMapConstant_: *mut Node,
    pub PropertyArrayMapConstant_: *mut Node,
    pub FixedDoubleArrayMapConstant_: *mut Node,
    pub WeakFixedArrayMapConstant_: *mut Node,
    pub HeapNumberMapConstant_: *mut Node,
    pub UndefinedConstant_: *mut Node,
    pub TheHoleConstant_: *mut Node,
    pub PropertyCellHoleConstant_: *mut Node,
    pub HashTableHoleConstant_: *mut Node,
    pub PromiseHoleConstant_: *mut Node,
    pub TdzHoleConstant_: *mut Node,
    pub UninitializedConstant_: *mut Node,
    pub OptimizedOutConstant_: *mut Node,
    pub StaleRegisterConstant_: *mut Node,
    pub TrueConstant_: *mut Node,
    pub FalseConstant_: *mut Node,
    pub NullConstant_: *mut Node,
    pub ZeroConstant_: *mut Node,
    pub MinusZeroConstant_: *mut Node,
    pub OneConstant_: *mut Node,
    pub MinusOneConstant_: *mut Node,
    pub NaNConstant_: *mut Node,
    pub EmptyStateValues_: *mut Node,
    pub SingleDeadTypedStateValues_: *mut Node,
    pub ExternalObjectMapConstant_: *mut Node,
    pub ContextCellMapConstant_: *mut Node,
    pub CEntryStub1Constant_: *mut Node,
    pub CEntryStub2Constant_: *mut Node,
    pub CEntryStub3Constant_: *mut Node,
    pub CEntryStub1WithBuiltinExitFrameConstant_: *mut Node,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for JSGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSGraph) { JSGraph::dtor(this) }
}

impl JSGraph {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MachineGraph::dtor(this as *mut MachineGraph); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        javascript: *mut JSOperatorBuilder,
        simplified: *mut SimplifiedOperatorBuilder,
        machine: *mut MachineOperatorBuilder,
    ) {
        MachineGraph::ctor(this as *mut MachineGraph, graph, common, machine);
        (*this).isolate_ = isolate;
        (*this).javascript_ = javascript;
        (*this).simplified_ = simplified;
        (*this).AllocateInYoungGenerationStubConstant_ = std::ptr::null_mut::<Node>();
        (*this).AllocateInOldGenerationStubConstant_ = std::ptr::null_mut::<Node>();
        (*this).WasmAllocateInYoungGenerationStubConstant_ = std::ptr::null_mut::<Node>();
        (*this).WasmAllocateInOldGenerationStubConstant_ = std::ptr::null_mut::<Node>();
        (*this).ArrayConstructorStubConstant_ = std::ptr::null_mut::<Node>();
        (*this).BigIntMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).BooleanMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).ToNumberBuiltinConstant_ = std::ptr::null_mut::<Node>();
        (*this).PlainPrimitiveToNumberBuiltinConstant_ = std::ptr::null_mut::<Node>();
        (*this).EmptyFixedArrayConstant_ = std::ptr::null_mut::<Node>();
        (*this).EmptyStringConstant_ = std::ptr::null_mut::<Node>();
        (*this).FixedArrayMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).PropertyArrayMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).FixedDoubleArrayMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).WeakFixedArrayMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).HeapNumberMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).UndefinedConstant_ = std::ptr::null_mut::<Node>();
        (*this).TheHoleConstant_ = std::ptr::null_mut::<Node>();
        (*this).PropertyCellHoleConstant_ = std::ptr::null_mut::<Node>();
        (*this).HashTableHoleConstant_ = std::ptr::null_mut::<Node>();
        (*this).PromiseHoleConstant_ = std::ptr::null_mut::<Node>();
        (*this).TdzHoleConstant_ = std::ptr::null_mut::<Node>();
        (*this).UninitializedConstant_ = std::ptr::null_mut::<Node>();
        (*this).OptimizedOutConstant_ = std::ptr::null_mut::<Node>();
        (*this).StaleRegisterConstant_ = std::ptr::null_mut::<Node>();
        (*this).TrueConstant_ = std::ptr::null_mut::<Node>();
        (*this).FalseConstant_ = std::ptr::null_mut::<Node>();
        (*this).NullConstant_ = std::ptr::null_mut::<Node>();
        (*this).ZeroConstant_ = std::ptr::null_mut::<Node>();
        (*this).MinusZeroConstant_ = std::ptr::null_mut::<Node>();
        (*this).OneConstant_ = std::ptr::null_mut::<Node>();
        (*this).MinusOneConstant_ = std::ptr::null_mut::<Node>();
        (*this).NaNConstant_ = std::ptr::null_mut::<Node>();
        (*this).EmptyStateValues_ = std::ptr::null_mut::<Node>();
        (*this).SingleDeadTypedStateValues_ = std::ptr::null_mut::<Node>();
        (*this).ExternalObjectMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).ContextCellMapConstant_ = std::ptr::null_mut::<Node>();
        (*this).CEntryStub1Constant_ = std::ptr::null_mut::<Node>();
        (*this).CEntryStub2Constant_ = std::ptr::null_mut::<Node>();
        (*this).CEntryStub3Constant_ = std::ptr::null_mut::<Node>();
        (*this).CEntryStub1WithBuiltinExitFrameConstant_ = std::ptr::null_mut::<Node>();
    }

    /// Used for stubs and runtime functions with no context. (alias: SMI zero)
    #[inline]
    pub unsafe fn NoContextConstant(this: *mut Self) -> TNode_Number { Self::ZeroConstant(this) }

    /// Creates a HeapConstant node for either true or false.
    #[inline]
    pub unsafe fn BooleanConstant(this: *mut Self, is_true: bool) -> TNode<Boolean> {
        if is_true {
            TNode::<Boolean>::new_T::<True>(Self::TrueConstant(this))
        } else {
            TNode::<Boolean>::new_T::<False>(Self::FalseConstant(this))
        }
    }

    #[inline]
    pub unsafe fn SmiConstant(this: *mut Self, immediate: i32) -> *mut Node {
        Self::ConstantNoHole(this, immediate as f64)
    }

    #[inline]
    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { (*this).javascript_ }

    #[inline]
    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder { (*this).simplified_ }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }
}
