// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{BasicMember_V8Console_93c9, kSizeOfUncompressedMember, kSizeofCompressedMember};
use crate::include::cppgc::persistent::{
    BasicPersistent_ConsoleDelegate_0828, BasicPersistent_Data_StrongPersistentPolicy,
    BasicPersistent_ManagedChannel_c866, BasicPersistent_MicrotaskQueue_1c92, BasicPersistent_MicrotaskQueue_46a3,
    BasicPersistent_MicrotaskQueue_8722, BasicPersistent_V8Console_StrongPersistentPolicy,
};
use crate::include::cppgc::trace_trait::{
    TraceDescriptor, TraceTraitBase_ConsoleDelegate, TraceTraitBase_Data, TraceTraitBase_ManagedChannel,
    TraceTraitBase_V8Console, internal_TraceTraitBase_MicrotaskQueue_5e31c,
    internal_TraceTraitBase_MicrotaskQueue_b29bb,
};
use crate::include::v8_cppgc::{
    TraceTrait_TracedReference_Object, TraceTrait_TracedReference_ObjectTemplate,
    TraceTrait_TracedReference_PrimitiveArray,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{
    TracedReference_Object, TracedReference_ObjectTemplate, TracedReference_PrimitiveArray,
};
use crate::src::inspector::v8_console::V8Console;

// *
// Visitor passed to trace methods. All managed pointers must have called the
// Visitor's trace method on them.
//
// \code
// class Foo final : public GarbageCollected<Foo> {
// public:
//  void Trace(Visitor* visitor) const {
//    visitor->Trace(foo_);
//    visitor->Trace(weak_foo_);
//  }
// private:
//  Member<Foo> foo_;
//  WeakMember<Foo> weak_foo_;
// };
// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor_vtable {
    pub destroy: unsafe fn(*mut Visitor),
    pub delete: unsafe fn(*mut Visitor),
    pub RegisterWeakCallback:
        unsafe fn(*mut Visitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent:
        unsafe fn(*mut Visitor, *const rt::c_void, Option<unsafe fn(*mut Visitor, *const rt::c_void)>, usize) -> bool,
    pub IsConcurrent: unsafe fn(*const Visitor) -> bool,
    pub Visit: unsafe fn(*mut Visitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut Visitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut Visitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub VisitMultipleCompressedMember:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor {
    pub vptr: *const rt::Table,
}

pub static Visitor_VTABLE: rt::Const<(rt::VTable<Visitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Visitor_TYPE_INFO.p(),
    slots: Visitor_vtable {
        destroy: Visitor::dtor,
        delete: |p0| unsafe {
            Visitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: Visitor::RegisterWeakCallback,
        DeferTraceToMutatorThreadIfConcurrent: Visitor::DeferTraceToMutatorThreadIfConcurrent,
        IsConcurrent: Visitor::IsConcurrent,
        Visit: Visitor::Visit,
        VisitWeak: Visitor::VisitWeak,
        VisitEphemeron: Visitor::VisitEphemeron,
        VisitWeakContainer: Visitor::VisitWeakContainer,
        HandleMovableReference: Visitor::HandleMovableReference,
        VisitMultipleUncompressedMember: Visitor::VisitMultipleUncompressedMember,
        VisitMultipleCompressedMember: Visitor::VisitMultipleCompressedMember,
    },
},));

pub static Visitor_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"N5cppgc7VisitorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor_Key {
    pub _empty: u8,
}

impl Visitor {
    #[inline]
    pub unsafe fn new(p1: Visitor_Key) -> Self {
        Self { vptr: &raw const Visitor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // *
    // Trace method for Member.
    //
    // \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace_V8Console(this: *mut Self, member: *const BasicMember_V8Console_93c9) {
        let value = BasicMember_V8Console_93c9::GetAtomic(member);
        Self::TraceImpl_V8Console(this, value);
    }

    // *
    // Trace method for inlined objects that are not allocated themselves but
    // otherwise follow managed heap layout and have a Trace() method.
    //
    // \param object reference of the inlined object.
    #[inline]
    pub unsafe fn Trace_TracedReference_Object(this: *mut Self, object: *const TracedReference_Object) {
        TraceTrait_TracedReference_Object::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_TracedReference_ObjectTemplate(this: *mut Self, object: *const TracedReference_ObjectTemplate) {
        TraceTrait_TracedReference_ObjectTemplate::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_TracedReference_PrimitiveArray(this: *mut Self, object: *const TracedReference_PrimitiveArray) {
        TraceTrait_TracedReference_PrimitiveArray::Trace(this, object as *const rt::c_void);
    }

    // *
    // Registers a weak callback that is invoked during garbage collection.
    //
    // \param callback to be invoked.
    // \param data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn RegisterWeakCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

    // *
    // Defers tracing an object from a concurrent thread to the mutator thread.
    // Should be called by Trace methods of types that are not safe to trace
    // concurrently.
    //
    // \param parameter tells the trace callback which object was deferred.
    // \param callback to be invoked for tracing on the mutator thread.
    // \param deferred_size size of deferred object.
    //
    // \returns false if the object does not need to be deferred (i.e. currently
    // traced on the mutator thread) and true otherwise (i.e. currently traced on
    // a concurrent thread).
    #[inline]
    pub unsafe fn DeferTraceToMutatorThreadIfConcurrent(
        this: *mut Self,
        parameter: *const rt::c_void,
        callback: Option<unsafe fn(*mut Self, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        // By default tracing is not deferred.
        false
    }

    // *
    // Checks whether the visitor is running concurrently to the mutator or not.
    #[inline]
    pub unsafe fn IsConcurrent(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, self_: *const rt::c_void, p2: TraceDescriptor) {}

    #[inline]
    pub unsafe fn VisitWeak(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
    }

    #[inline]
    pub unsafe fn VisitWeakContainer(
        this: *mut Self,
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn HandleMovableReference(this: *mut Self, p1: *mut *const rt::c_void) {}

    #[inline]
    pub unsafe fn VisitMultipleUncompressedMember(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start as *const i8;
        let end: *const i8 = it.add(len.wrapping_mul(kSizeOfUncompressedMember));
        while it < end {
            'next: {
                let current = it as *const RawPointer;
                let object = RawPointer::LoadAtomic(current);
                if object.is_null() {
                    break 'next;
                }
                ((**(this as *const *const Visitor_vtable)).Visit)(
                    this,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(kSizeOfUncompressedMember);
        }
    }

    #[inline]
    pub unsafe fn VisitMultipleCompressedMember(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start as *const i8;
        let end: *const i8 = it.add(len.wrapping_mul(kSizeofCompressedMember));
        while it < end {
            'next: {
                let current = it as *const CompressedPointer;
                let object = CompressedPointer::LoadAtomic(current);
                if object.is_null() {
                    break 'next;
                }
                ((**(this as *const *const Visitor_vtable)).Visit)(
                    this,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(kSizeofCompressedMember);
        }
    }

    #[inline]
    pub unsafe fn TraceImpl_V8Console(this: *mut Self, t: *const V8Console) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_V8Console::GetTraceDescriptor(t as *const rt::c_void),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor_vtable {
    pub destroy: unsafe fn(*mut RootVisitor),
    pub delete: unsafe fn(*mut RootVisitor),
    pub VisitRoot: unsafe fn(*mut RootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub VisitWeakRoot: unsafe fn(
        *mut RootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor {
    pub vptr: *const rt::Table,
}

pub static RootVisitor_VTABLE: rt::Const<(rt::VTable<RootVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RootVisitor_TYPE_INFO.p(),
    slots: RootVisitor_vtable {
        destroy: RootVisitor::dtor,
        delete: |p0| unsafe {
            RootVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRoot: |p0, p1, p2, p3| unsafe { RootVisitor::VisitRoot(p0, p1, p2, rt::same_bytes(p3)) },
        VisitWeakRoot: |p0, p1, p2, p3, p4, p5| unsafe {
            RootVisitor::VisitWeakRoot(p0, p1, p2, p3, p4, rt::same_bytes(p5))
        },
    },
},));

pub static RootVisitor_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N5cppgc8internal11RootVisitorE"));

impl RootVisitor {
    #[inline]
    pub unsafe fn new(p1: Visitor_Key) -> Self {
        Self { vptr: &raw const RootVisitor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn Trace_4897(this: *mut Self, p: *const BasicPersistent_ConsoleDelegate_0828) {
        let object = Self::Extract_e404(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_ConsoleDelegate::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_8005(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5f88(this: *mut Self, p: *const BasicPersistent_MicrotaskQueue_8722) {
        let object = Self::Extract_bbf3(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_MicrotaskQueue_5e31c::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_f7e1(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f2d3(this: *mut Self, p: *const BasicPersistent_V8Console_StrongPersistentPolicy) {
        let object = Self::Extract_71f5(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_V8Console::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_662d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_dcd7(this: *mut Self, p: *const BasicPersistent_Data_StrongPersistentPolicy) {
        let object = Self::Extract_af9e(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Data::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_454b(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7ee9(this: *mut Self, p: *const BasicPersistent_ManagedChannel_c866) {
        let object = Self::Extract_8881(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_ManagedChannel::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6a9d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_313b(this: *mut Self, p: *const BasicPersistent_MicrotaskQueue_46a3) {
        let object = Self::Extract_8d37(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_MicrotaskQueue_b29bb::GetTraceDescriptor(object),
            Some(Self::HandleWeak_e5b4),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_4949(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4556(this: *mut Self, p: *const BasicPersistent_MicrotaskQueue_1c92) {
        let object = Self::Extract_537b(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_MicrotaskQueue_5e31c::GetTraceDescriptor(object),
            Some(Self::HandleWeak_0968),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_79a6(p)),
        );
    }

    #[inline]
    pub unsafe fn VisitRoot(this: *mut Self, p1: *const rt::c_void, p2: TraceDescriptor, p3: SourceLocation) {}

    #[inline]
    pub unsafe fn VisitWeakRoot(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: *const rt::c_void,
        p5: SourceLocation,
    ) {
    }

    #[inline]
    pub unsafe fn Extract_8d37(p: *const BasicPersistent_MicrotaskQueue_46a3) -> *const rt::c_void {
        BasicPersistent_MicrotaskQueue_46a3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_e404(p: *const BasicPersistent_ConsoleDelegate_0828) -> *const rt::c_void {
        BasicPersistent_ConsoleDelegate_0828::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_bbf3(p: *const BasicPersistent_MicrotaskQueue_8722) -> *const rt::c_void {
        BasicPersistent_MicrotaskQueue_8722::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_537b(p: *const BasicPersistent_MicrotaskQueue_1c92) -> *const rt::c_void {
        BasicPersistent_MicrotaskQueue_1c92::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_71f5(p: *const BasicPersistent_V8Console_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_V8Console_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_af9e(p: *const BasicPersistent_Data_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Data_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_8881(p: *const BasicPersistent_ManagedChannel_c866) -> *const rt::c_void {
        BasicPersistent_ManagedChannel_c866::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn ExtractLocation_4949(p: *const BasicPersistent_MicrotaskQueue_46a3) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8005(p: *const BasicPersistent_ConsoleDelegate_0828) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_f7e1(p: *const BasicPersistent_MicrotaskQueue_8722) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_79a6(p: *const BasicPersistent_MicrotaskQueue_1c92) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_662d(p: *const BasicPersistent_V8Console_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_454b(p: *const BasicPersistent_Data_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6a9d(p: *const BasicPersistent_ManagedChannel_c866) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn HandleWeak_e5b4(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_MicrotaskQueue_46a3;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_MicrotaskQueue_MicrotaskQueue_ptr_const_47_37d58(
            info,
            BasicPersistent_MicrotaskQueue_46a3::GetFromGC(weak),
        ) {
            BasicPersistent_MicrotaskQueue_46a3::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_0968(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_MicrotaskQueue_1c92;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_MicrotaskQueue_MicrotaskQueue_ptr_const_47_7788f(
            info,
            BasicPersistent_MicrotaskQueue_1c92::GetFromGC(weak),
        ) {
            BasicPersistent_MicrotaskQueue_1c92::ClearFromGC(weak);
        }
    }
}
