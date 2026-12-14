use std::cell::RefCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::api::Connection;
use crate::models::ToolbarModel;
use crate::util::{action_entry0, action_entry1};
use crate::views::BookmarksPage;

mod imp {
    use super::*;

    #[derive(Debug, Default, glib::Properties, gtk::CompositeTemplate)]
    #[properties(wrapper_type = super::DinghyClient)]
    #[template(resource = "/io/github/jpadgett314/Dinghy/views/client/client.ui")]
    pub struct DinghyClient {
        #[property(get)]
        pub actions: gio::SimpleActionGroup,
        #[property(get, set, nullable)]
        pub connection: RefCell<Option<Connection>>,
        #[property(get, set, nullable)]
        pub settings: RefCell<Option<gio::Settings>>,
        #[property(get, set, nullable)]
        pub toolbar_model: RefCell<Option<ToolbarModel>>,
        #[template_child]
        pub toolbar_bindings: TemplateChild<glib::BindingGroup>,
        #[template_child]
        pub bookmarks: TemplateChild<BookmarksPage>,
        #[template_child]
        pub search_entry: TemplateChild<gtk::SearchEntry>,
        #[template_child]
        pub search_bar: TemplateChild<gtk::SearchBar>,
        #[template_child]
        pub search_toggle_button: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub status_stack: TemplateChild<gtk::Stack>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DinghyClient {
        const NAME: &'static str = "DinghyClient";
        type Type = super::DinghyClient;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            glib::BindingGroup::ensure_type();
            BookmarksPage::ensure_type();
            klass.bind_template();
            klass.bind_template_instance_callbacks();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for DinghyClient {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().setup_gactions();

            self.toolbar_bindings
                .bind("searchbar-open", &*self.search_toggle_button, "active")
                .bidirectional()
                .build();
            self.toolbar_bindings
                .bind("searchbar-open", &*self.search_bar, "search-mode-enabled")
                .bidirectional()
                .build();
        }

        fn dispose(&self) {
            self.dispose_template();
        }
    }

    impl WidgetImpl for DinghyClient {}
    impl BoxImpl for DinghyClient {}
}

glib::wrapper! {
    pub struct DinghyClient(ObjectSubclass<imp::DinghyClient>)
        @extends gtk::Widget, gtk::Box,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

#[gtk::template_callbacks]
impl DinghyClient {
    fn setup_gactions(&self) {
        self.actions().add_action_entries([
            action_entry0(self, "refresh", Self::refresh),
            action_entry1(self, "search", Some(glib::VariantTy::STRING), Self::on_search_action),
        ]);
    }

    fn on_search_action(&self, param: Option<&glib::Variant>) {
        let query = param.unwrap().get::<String>().unwrap();
        let Some(toolbar) = self.toolbar_model() else {
            return;
        };

        self.imp().search_entry.set_property("text", &query);
        toolbar.set_query(query);
        toolbar.set_searchbar_open(true);
    }

    #[template_callback]
    fn on_search_changed(&self, entry: &gtk::SearchEntry) {
        if let Some(toolbar) = self.toolbar_model() {
            toolbar.set_query(entry.text().to_string());
        }
    }

    #[template_callback]
    fn on_retry_clicked(&self) {
        self.imp().status_stack.set_visible_child_name("content");
        self.refresh();
    }

    #[template_callback(function)]
    fn get_status_page(lost: bool) -> &'static str {
        match lost {
            false => "content",
            true => "server-unavailable",
        }
    }

    #[template_callback(function)]
    fn invert_bool(value: bool) -> bool {
        !value
    }

    pub fn bookmarks(&self) -> BookmarksPage {
        self.imp().bookmarks.get()
    }

    pub fn refresh(&self) {
        self.bookmarks().refresh();
    }
}
