// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_inspector::{V8Inspector_ManagedChannel, V8Inspector_ManagedChannel_vtable};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotaskQueue_vtable};
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::inspector::v8_console::{
    TaskInfo, V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data,
};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray, InlinedObject, InlinedObject_Inner, SimpleGCed,
};

/// *
/// Describes how to trace an object, i.e., how to visit all Oilpan-relevant
/// fields of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDescriptor {
    /// *
    /// Adjusted base pointer, i.e., the pointer to the class inheriting directly
    /// from GarbageCollected, of the object that is being traced.
    pub base_object_payload: *const rt::c_void,
    /// *
    /// Callback for tracing the object.
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitFromInnerAddressImpl {
    pub _empty: u8,
}

/// *
/// Trait specifying how the garbage collector processes an object of type T.
///
/// Advanced users may override handling by creating a specialization for their
/// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type TraceTraitBase_CompactableHolder_10 = TraceTraitBase<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBase_CompactableHolder_1 = TraceTraitBase<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBase_CompactableHolder_3 = TraceTraitBase<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBase_GCedWithInlinedArray_Large = TraceTraitBase<GCedWithInlinedArray<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBase_GCedWithInlinedArray_Small = TraceTraitBase<GCedWithInlinedArray<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type internal_TraceTraitBase_Inner_c3c83 = TraceTraitBase<InlinedObject_Inner<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBase_InlinedObject_Large = TraceTraitBase<InlinedObject<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type internal_TraceTraitBase_Inner_a0f52 = TraceTraitBase<InlinedObject_Inner<SimpleGCed<64>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBase_InlinedObject_Small = TraceTraitBase<InlinedObject<SimpleGCed<64>>>;

impl<T: Copy> TraceTraitBase<T> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_7fd75(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_3a063::<T>::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase<MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1d6c8(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_a01a8(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d68bf(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const MicrotaskQueue_vtable)).Trace)(self_ as *const MicrotaskQueue, visitor);
    }
}

impl TraceTraitBase<crate::src::execution::microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_04484(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::src::execution::microtask_queue::MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_61c72(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_30430(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::src::execution::microtask_queue::MicrotaskQueue::Trace(
            self_ as *const crate::src::execution::microtask_queue::MicrotaskQueue,
            visitor,
        );
    }
}

impl TraceTraitBase<V8Console_CommandLineAPIScope_Data> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ea32d(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<V8Console_CommandLineAPIScope_Data>::internal_GetTraceDescriptor_void_ptr_02b51(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_595cf(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console_CommandLineAPIScope_Data::Trace(self_ as *const V8Console_CommandLineAPIScope_Data, visitor);
    }
}

impl TraceTraitBase<V8Console> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_32249(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<V8Console>::internal_GetTraceDescriptor_void_ptr_468f8(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_3141f(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console::Trace(self_ as *const V8Console, visitor);
    }
}

impl TraceTraitBase<V8Inspector_ManagedChannel> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d1279(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<V8Inspector_ManagedChannel>::internal_GetTraceDescriptor_void_ptr_46a8f(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_aa5b8(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const V8Inspector_ManagedChannel_vtable)).Trace)(
            self_ as *const V8Inspector_ManagedChannel,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedBuffer> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b474e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2667c(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7046c(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4c21e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_13707(visitor: *mut Visitor, self_: *const rt::c_void) {
        WasmMemoryMapDescriptor::Trace(self_ as *const WasmMemoryMapDescriptor, visitor);
    }
}

impl TraceTraitBase<ChannelWrapper> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f72eb(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Inspector_ManagedChannel::Trace(self_ as *const V8Inspector_ManagedChannel, visitor);
    }
}

impl TraceTraitBase<TaskInfo> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_92347(visitor: *mut Visitor, self_: *const rt::c_void) {
        TaskInfo::Trace(self_ as *const TaskInfo, visitor);
    }
}

impl TraceTraitBase<V8Console_CommandLineAPIData> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a41a1(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console_CommandLineAPIData::Trace(self_ as *const V8Console_CommandLineAPIData, visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_14d4b<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type TraceTraitImpl_CompactableHolder_10_0 = internal_TraceTraitImpl_14d4b<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImpl_CompactableHolder_1_0 = internal_TraceTraitImpl_14d4b<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImpl_CompactableHolder_3_0 = internal_TraceTraitImpl_14d4b<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImpl_GCedWithInlinedArray_Large_0 =
    internal_TraceTraitImpl_14d4b<GCedWithInlinedArray<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImpl_GCedWithInlinedArray_Small_0 =
    internal_TraceTraitImpl_14d4b<GCedWithInlinedArray<SimpleGCed<64>>>;

impl internal_TraceTraitImpl_14d4b<MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a01a8(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MicrotaskQueue>::internal_Trace_Visitor_ptr_void_ptr_d68bf),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::src::execution::microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_61c72(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::src::execution::microtask_queue::MicrotaskQueue>::internal_Trace_Visitor_ptr_void_ptr_30430) }
    }
}

impl internal_TraceTraitImpl_14d4b<V8Console> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_468f8(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<V8Console>::internal_Trace_Visitor_ptr_void_ptr_3141f),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<V8Console_CommandLineAPIScope_Data> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_02b51(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<V8Console_CommandLineAPIScope_Data>::internal_Trace_Visitor_ptr_void_ptr_595cf,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<V8Inspector_ManagedChannel> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_46a8f(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<V8Inspector_ManagedChannel>::internal_Trace_Visitor_ptr_void_ptr_aa5b8),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_3a063<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> internal_TraceTraitImpl_3a063<T> {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}
