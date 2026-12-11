use com::production::ClassAllocation;
use com::sys::{HRESULT, S_OK};

com::interfaces! {
    #[uuid("EFF8970E-C50F-45E0-9284-291CE5A6F771")]
    pub unsafe interface IAnimal: com::interfaces::IUnknown {
        pub unsafe fn Feed(&self, amount: u32) -> HRESULT;
    }
}

com::class! {
    pub class Cat: IAnimal {
        count: u32,
    }

    impl IAnimal for Cat {
        fn Feed(&self, amount: u32) -> HRESULT {
            let _total = self.count + amount;
            S_OK
        }
    }
}

pub fn allocate(count: u32) -> ClassAllocation<Cat> {
    Cat::allocate(count)
}

pub unsafe fn feed(animal: &IAnimal) -> HRESULT {
    animal.Feed(3u32)
}
