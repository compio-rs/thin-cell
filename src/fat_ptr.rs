use std::mem::MaybeUninit;

/// Opaque wide-pointer metadata word preserving vtable pointer provenance
/// as well as slice lengths.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Metadata(MaybeUninit<usize>);

impl Metadata {
    pub const ZERO: Self = Self(MaybeUninit::new(0));
}

#[repr(C)]
union FatPtrUnion<T: ?Sized> {
    ptr: *const T,
    component: FatPtr,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct FatPtr {
    pub ptr: *mut (),
    pub metadata: Metadata,
}

pub const fn is_sized<T: ?Sized>() -> bool {
    size_of::<*const T>() == size_of::<*const ()>()
}

impl FatPtr {
    const fn assert_fat<T: ?Sized>() {
        const {
            assert!(
                !is_sized::<T>(),
                "`T` must be a `!Thin` type, i.e., `*mut T` must be a fat pointer"
            );
            assert!(
                size_of::<*const T>() == size_of::<FatPtr>()
                    && align_of::<*const T>() == align_of::<FatPtr>(),
                "unsupported wide pointer layout"
            );
        }
    }

    /// Converts a raw fat pointer to its components.
    pub const fn from_ptr<T: ?Sized>(ptr: *const T) -> Self {
        Self::assert_fat::<T>();

        let fat = FatPtrUnion { ptr };
        unsafe { fat.component }
    }

    /// Converts the components back into a raw fat pointer.
    pub const fn into_ptr<T: ?Sized>(self) -> *const T {
        let fat = FatPtrUnion { component: self };
        unsafe { fat.ptr }
    }
}
