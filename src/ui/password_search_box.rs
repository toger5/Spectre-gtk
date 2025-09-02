use crate::model::g_site::*;
use crate::spectre;
use adw::prelude::*;
use adw::subclass::prelude::*;
use glib::subclass::Signal;
use gtk::glib;
use once_cell::sync::Lazy;
use std::cell::{RefCell, RefMut};
use std::env;
use std::rc::Rc;
use std::str::FromStr;
use gtk::prelude::*;
use gtk::{Entry, Overlay, CssProvider, StyleContext, STYLE_PROVIDER_PRIORITY_APPLICATION};

mod imp {
    use super::*;
    use crate::spectre::num::FromPrimitive;
    // use gtk::subclass::prelude::*;

    #[derive(Debug, Default)]
    pub struct PasswordSearchBox {
        pub site: RefCell<Option<GSite>>,
        pub password_label: RefCell<Option<gtk::Label>>,
        pub site_entry: RefCell<Option<gtk::Entry>>,
        pub transparent_entry: RefCell<Option<gtk::Entry>>,
        pub create_copy_button: RefCell<Option<gtk::Button>>,
        pub user: Rc<RefCell<Option<spectre::User>>>,
        pub user_key: Rc<RefCell<Option<spectre::UserKey>>>,
        //TODO rethink when the pwd is shown...
        pub password_show_button: RefCell<Option<gtk::ToggleButton>>,
        pub hbox_bottom: RefCell<Option<gtk::Box>>,
        pub hbox_top: RefCell<Option<gtk::Box>>,
        pub type_combo_box: RefCell<Option<gtk::ComboBoxText>>,
        // pub version: RefCell<spectre::AlgorithmVersion>
        // pub v1_button: RefCell<Option<gtk::ToggleButton>>,
        // pub v2_button: RefCell<Option<gtk::ToggleButton>>,
        // pub v3_button: RefCell<Option<gtk::ToggleButton>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PasswordSearchBox {
        const NAME: &'static str = "PasswordSearchBox";
        type Type = super::PasswordSearchBox;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("box");
        }
    }
    impl ObjectImpl for PasswordSearchBox {
        fn constructed(&self) {
            use gtk::*;
            self.parent_constructed();
            let obj = self.obj();
            obj.set_css_classes(&["item", "bottom"]);
            obj.set_halign(Align::Center);
            obj.set_size_request(490, -1);
            obj.set_valign(Align::Start);
            obj.set_orientation(Orientation::Vertical);
            obj.set_spacing(20);
            obj.set_margin_bottom(50);
            obj.set_margin_top(50);

            let password_label = gtk::Label::builder()
                .hexpand_set(true)
                .halign(Align::Fill)
                .label("Password")
                .margin_bottom(30)
                .css_classes(vec![String::from("monospace"), String::from("pwd-preview")])
                .build();
            obj.append(&password_label);

            let hbox_top = gtk::Box::new(Orientation::Horizontal, 15);
            obj.append(&hbox_top);

            let hbox_bottom = gtk::Box::new(gtk::Orientation::Horizontal, 30);
            obj.append(&hbox_bottom);

            let site_entry = gtk::Entry::builder()
                .halign(Align::Fill)
                .valign(Align::Fill)
                .css_classes(vec![String::from("site-name-entry")])
                .hexpand(true)
                .build();
            
            let transparent_entry = gtk::Entry::builder()
            .css_classes(vec![String::from("site-name-entry"),String::from("transparent-entry")])
            .sensitive(false)
            .halign(gtk::Align::Fill)
            .valign(gtk::Align::Fill)
            .hexpand(true)
            .build();
        
            // Create the overlay and transparent entry
            let entry_overlay = Overlay::new();
            
            // Add the site_entry and transparent_entry to the overlay
            entry_overlay.set_child(Some(&site_entry));
            entry_overlay.add_overlay(&transparent_entry);
            
            hbox_top.append(&entry_overlay);
            
            let hbox_bottom_left = gtk::Box::new(gtk::Orientation::Vertical, 0);
            hbox_bottom_left.set_hexpand(true);
            hbox_bottom.append(&hbox_bottom_left);

            let hbox_bottom_left_bottom = gtk::Box::new(gtk::Orientation::Horizontal, 20);
            hbox_bottom_left.append(&hbox_bottom_left_bottom);

            let hbox_linked = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            hbox_linked.add_css_class("linked");
            hbox_linked.set_valign(Align::Center);
            let mut last_button: Option<gtk::ToggleButton> = None;
            for i in 0..4 {
                let button = gtk::ToggleButton::with_label(&format!("V{}", i));
                button.add_css_class("tiny");
                if let Some(b) = last_button {
                    button.set_group(Some(&b));
                }
                hbox_linked.append(&button);
                if spectre::AlgorithmVersion::from_i32(i).unwrap() == spectre::ALGORITHM_VERSION_DEFAULT {
                    button.set_active(true);
                }
                button.connect_active_notify(glib::clone!(@weak obj => move |button| {
                    let self_ = PasswordSearchBox::from_instance(&obj);
                    if button.is_active(){
                        if let Some(s) = self_.site.borrow().as_ref() {
                                let v = spectre::AlgorithmVersion::from_i32(i).unwrap();
                                s.set_descriptor_version(v)
                        }
                }
                }));
                last_button = Some(button);
            }
            hbox_bottom_left_bottom.append(&hbox_linked);
            let type_combo_box = gtk::ComboBoxText::new();
            for res_type in spectre::ResultType::iterable() {
                type_combo_box.append(Some(&res_type.to_string()), &res_type.to_string());
            }
            let a_id = spectre::ResultTypeDefault.to_string();
            type_combo_box.set_active_id(Some(&a_id));
            hbox_bottom_left_bottom.append(&type_combo_box);
            let password_show_button = gtk::ToggleButton::with_label("Hidden");
            password_show_button.set_halign(gtk::Align::End);
            password_show_button.add_css_class("tiny");
            password_show_button.set_has_frame(false);
            hbox_bottom_left_bottom.append(&password_show_button);
            let create_copy_button = gtk::Button::builder()
                .valign(gtk::Align::End)
                .vexpand(true)
                .valign(Align::Fill)
                .width_request(120)
                .label("Copy")
                .sensitive(false)
                .css_classes(vec![String::from("suggested-action")])
                .build();
            hbox_top.append(&create_copy_button);

            *self.hbox_top.borrow_mut() = Some(hbox_top);
            *self.hbox_bottom.borrow_mut() = Some(hbox_bottom);
            *self.site_entry.borrow_mut() = Some(site_entry);
            *self.transparent_entry.borrow_mut() = Some(transparent_entry);
            *self.create_copy_button.borrow_mut() = Some(create_copy_button);
            *self.password_label.borrow_mut() = Some(password_label);
            *self.password_show_button.borrow_mut() = Some(password_show_button);
            *self.type_combo_box.borrow_mut() = Some(type_combo_box);
        }

        fn dispose(&self) {
            // Child widgets need to be manually unparented in `dispose()`.
            if let Some(child) = self.hbox_bottom.borrow_mut().take() {
                child.unparent();
            }
            if let Some(child) = self.hbox_top.borrow_mut().take() {
                child.unparent();
            }
        }
        fn signals() -> &'static [Signal] {
            static SIGNALS: Lazy<Vec<Signal>> = Lazy::new(|| {
                vec![
                    Signal::builder("search-changed").param_types([GSite::static_type()]).build(),
                    Signal::builder("copy-create-activated").param_types([GSite::static_type()]).build(),
                    // Signal::builder("version-changed", &[GSite::static_type().into()], <()>::static_type().into()).build(),
                    // Signal::builder("type-changed", &[GSite::static_type().into()], <()>::static_type().into()).build(),
                ]
            });
            SIGNALS.as_ref()
        }
    }

    impl WidgetImpl for PasswordSearchBox {}
    impl BoxImpl for PasswordSearchBox {}
}

glib::wrapper! {
    pub struct PasswordSearchBox(ObjectSubclass<imp::PasswordSearchBox>)
    @extends gtk::Box, gtk::Widget, @implements gtk::ConstraintTarget, gtk::Orientable;
}
pub enum CopyButtonMode {
    Create,
    Disabled,
    Copy,
}
impl PasswordSearchBox {
    pub fn new() -> Self {
        glib::Object::builder().build()
    }

    pub fn setup_user(&self, usr: Rc<RefCell<Option<spectre::User>>>, usr_key: Rc<RefCell<Option<spectre::UserKey>>>) {
        let mut self_ = imp::PasswordSearchBox::from_instance(&self);
        self_.user.replace(*usr.borrow());
        self_.user_key.replace(*usr_key.borrow());
        // *self_.user.borrow_mut() = *usr.borrow();
        self.connect_events();
    }
    fn set_copy_button_mode(&self, mode: &CopyButtonMode) {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        let create_copy_button = self_.create_copy_button.borrow().as_ref().unwrap().clone();
        match mode {
            CopyButtonMode::Copy => {
                create_copy_button.set_label("Copy");
                create_copy_button.set_sensitive(true);
                create_copy_button.set_css_classes(&["suggested-action"]);
            }
            CopyButtonMode::Create => {
                create_copy_button.set_label("Create");
                create_copy_button.set_sensitive(true);
                create_copy_button.set_css_classes(&["create-action"]);
            }
            CopyButtonMode::Disabled => {
                create_copy_button.set_label("Copy");
                create_copy_button.set_sensitive(false);
                create_copy_button.set_css_classes(&[]);
            }
        }
    }
    fn calculate_copy_button_mode(&self) -> CopyButtonMode {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        let user = self_.user.clone();
        let entry = self_.site_entry.clone();
        if user.borrow().as_ref().unwrap().has_site(&entry.borrow().as_ref().unwrap().text().to_string()) {
            CopyButtonMode::Copy
        } else if entry.borrow().as_ref().unwrap().text().len() > 0 {
            CopyButtonMode::Create
        } else {
            CopyButtonMode::Disabled
        }
    }
    fn connect_events(&self) {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        let self_clone = self.clone();
        let user = self_.user.clone();

        let create_copy_button = self_.create_copy_button.borrow().as_ref().unwrap().clone();
        let site_entry = self_.site_entry.borrow().as_ref().unwrap().clone();
        site_entry.connect_changed(move |entry| {
            let self_ = imp::PasswordSearchBox::from_instance(&self_clone);
            self_.site.borrow().as_ref().unwrap().set_descriptor_name(&entry.text().to_string());
            self_clone.update_password_label();
            self_clone.set_copy_button_mode(&self_clone.calculate_copy_button_mode());
            let site_clone = self_.site.clone();
            {
                println!("{:?}", self_.site.try_borrow_mut());
            }
            self_clone.emit_by_name::<()>("search-changed", &[&site_clone.borrow().as_ref().unwrap()]);
        });
        
        let transparent_entry = self_.transparent_entry.borrow().as_ref().unwrap().clone();

        // Create a key event controller for handling tab key press
        let key_controller = gtk::EventControllerKey::new();
        site_entry.add_controller(key_controller.clone());
        
        key_controller.connect_key_pressed(move |_controller, keyval, _keycode, _state| {
            if keyval == gtk::gdk::Key::Tab {
                // Get the topmost site text
                let topmost_site_text = transparent_entry.text();

                // Set the text of the site_entry
                site_entry.set_text(&topmost_site_text);

                // Optionally, move the cursor to the end of the text
                site_entry.set_position(topmost_site_text.len() as i32);

                // Stop further handling of the event
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    
        // I want the code here 

        let self_clone = self.clone();
        let password_show_button = self_.password_show_button.borrow().as_ref().unwrap().clone();
        password_show_button.connect_toggled(move |button| {
            self_clone.update_password_label();
        });
        let self_clone = self.clone();
        let create_copy_button = self_.create_copy_button.borrow().as_ref().unwrap().clone();
        let entry = self_.site_entry.borrow().as_ref().unwrap().clone();
        // let self_site = self_.site.borrow().as_ref().unwrap().clone();
        create_copy_button.connect_clicked(glib::clone!(@weak self as self_clone => move |_| {
            let self_ = imp::PasswordSearchBox::from_instance(&self_clone);
            self_clone.emit_by_name::<()>("copy-create-activated",  &[&self_.site.borrow().as_ref().unwrap()]);
        }));
        // let self_site = self_.site.borrow().as_ref().unwrap().clone();
        let site_entry = self_.site_entry.borrow().as_ref().unwrap().clone();
        site_entry.connect_activate(glib::clone!(@weak self as self_clone => move |entry|{
            let self_ = imp::PasswordSearchBox::from_instance(&self_clone);
            let site_clone = self_.site.clone();
            self_clone.emit_by_name::<()>("copy-create-activated",  &[&site_clone.borrow().as_ref().unwrap()]);
        }));
        let type_combo_box = self_.type_combo_box.borrow().as_ref().unwrap().clone();
        type_combo_box.connect_changed(glib::clone!(@weak self as self_clone => move |combo_box| {
            let self_ = imp::PasswordSearchBox::from_instance(&self_clone);
            self_.site.borrow().as_ref().unwrap().set_descriptor_type(spectre::ResultType::from_str(&combo_box.active_id().unwrap()).ok().unwrap());
            self_clone.emit_by_name::<()>("search-changed", &[&self_.site.borrow().as_ref().unwrap()]);
            self_clone.update_password_label();
        }));
        // button.connect_clicked(clone!(@weak self as tag => move |_btn| {
        // }));
    }
    pub fn set_site(&self, site: &GSite) {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        {
            let res = self_.site.try_borrow_mut();
            println!("{:?}", res);
        }
        *self_.site.borrow_mut() = Some(site.clone());
        let new_site_name = site.descriptor_name();
        //update combo box
        let type_combo_box = self_.type_combo_box.borrow().as_ref().unwrap().clone();
        let result_type = site.descriptor().result_type;
        let a_id = result_type.to_string();
        // println!("{}", a_id);
        type_combo_box.set_active_id(Some(&a_id));
        let current_site_name = self_.site_entry.borrow().as_ref().unwrap().text();
        println!("current: {:?}", new_site_name);
        println!("new:     {:?}", current_site_name);
        if current_site_name != new_site_name {
            self_.site_entry.borrow().as_ref().unwrap().set_text(&new_site_name);
        }
        self.update_password_label();
    }
    fn update_password_label(&self) {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        let self_clone = self.clone();
        let password_label = self_.password_label.borrow().as_ref().unwrap().clone();

        // Get Password for label
        // TODO remove hardcoded password_type
        // let password_type: spectre::ResultType = spectre::ResultType::TemplateLong;
        let password_show_button = self_.password_show_button.borrow().as_ref().unwrap().clone();
        if password_show_button.is_active() {
            password_label.set_text("Hidden");
            return;
        }
        password_label.set_text(&self_.site.borrow().as_ref().unwrap().get_password(*self_.user_key.borrow().as_ref().unwrap()))
    }
    pub fn get_site_entry(&self) -> RefCell<Option<gtk::Entry>> {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        self_.site_entry.clone()
    }
    pub fn get_transparent_entry(&self) -> RefCell<Option<gtk::Entry>> {
        let self_ = imp::PasswordSearchBox::from_instance(&self);
        self_.transparent_entry.clone()
    }
}
