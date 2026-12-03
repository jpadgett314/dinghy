use std::cell::{Cell, OnceCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};

use crate::api::{BookmarkToAdd, BookmarkStorage};
use crate::util::{fix_url, NaturalWidthShim};
use crate::widgets::TagEntryRow;

mod imp {
    use super::*;

    #[derive(Debug, Default, glib::Properties, gtk::CompositeTemplate)]
    #[properties(wrapper_type = super::AddBookmarkDialog)]
    #[template(resource = "/io/github/jpadgett314/Dinghy/views/add_bookmark/add_bookmark.ui")]
    pub struct AddBookmarkDialog {
        #[property(get, set, construct_only)]
        pub bookmark_storage: OnceCell<BookmarkStorage>,
        #[property(get, set)]
        pub error: Cell<bool>,
        #[property(get, set)]
        pub pending: Cell<bool>,
        #[template_child]
        pub url_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub name_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub description_row: TemplateChild<adw::EntryRow>,
        #[template_child]
        pub tags_row: TemplateChild<TagEntryRow>,
        #[template_child]
        pub create_button: TemplateChild<gtk::Button>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AddBookmarkDialog {
        const NAME: &'static str = "AddBookmarkDialog";
        type Type = super::AddBookmarkDialog;
        type ParentType = adw::Dialog;

        fn class_init(klass: &mut Self::Class) {
            NaturalWidthShim::ensure_type();
            TagEntryRow::ensure_type();
            klass.bind_template();
            klass.bind_template_instance_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for AddBookmarkDialog {
        fn dispose(&self) {
            self.dispose_template();
        }
    }
    impl WidgetImpl for AddBookmarkDialog {}
    impl AdwDialogImpl for AddBookmarkDialog {}
}

glib::wrapper! {
    pub struct AddBookmarkDialog(ObjectSubclass<imp::AddBookmarkDialog>)
        @extends gtk::Widget, adw::Dialog,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

#[gtk::template_callbacks]
impl AddBookmarkDialog {
    pub fn new(storage: &BookmarkStorage) -> Self {
        glib::Object::builder()
            .property("bookmark-storage", storage)
            .build()
    }

    #[template_callback]
    fn on_cancel_clicked(&self) {
        self.close();
    }

    #[template_callback]
    fn on_create_clicked(&self) {
        let imp = self.imp();

        let url: String = fix_url(&imp.url_row.text().as_str());
        imp.url_row.set_text(&url);

        let bookmark = BookmarkToAdd {
            url,
            title: Some(imp.name_row.text().to_string()),
            description: Some(imp.description_row.text().to_string()),
            tag_names: Some(imp.tags_row.tag_names().iter().map(|tag| tag.to_string()).collect()),
        };

        let api = self.bookmark_storage();
        let obj = self.clone();

        glib::spawn_future_local(async move {
            obj.set_pending(true);
            let result = gio::spawn_blocking(move || api.create(&bookmark)).await;
            obj.set_pending(false);
            let success = matches!(result, Ok(Some(_)));
            obj.set_error(!success);

            if success {
                obj.set_error(false);
                let message = gettext("Bookmark created");
                let _ = obj.activate_action("win.toast", Some(&message.to_variant()));
                let _ = obj.activate_action("client.refresh", None);
                obj.close();
            }
        });
    }

    #[template_callback(function)]
    fn is_not(value: bool) -> bool {
        !value
    }

    #[template_callback(function)]
    fn if_both(value1: bool, value2: bool) -> bool {
        value1 && value2
    }

    #[template_callback(function)]
    fn to_status_text(error: bool) -> String {
        match error {
            _ => gettext("Failed to create bookmark")
        }
    }
}
