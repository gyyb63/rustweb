use sea_orm::entity::prelude::*;

pub mod category {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "herb_category")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "category_code")]
        pub category_code: String,
        #[sea_orm(column_name = "category_name")]
        pub category_name: String,
        #[sea_orm(column_name = "parent_id")]
        pub parent_id: i32,
        pub sort: i32,
        pub status: i32,
        pub description: Option<String>,
        pub create_time: DateTime,
        pub update_time: DateTime,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod origin {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "herb_origin")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "origin_code")]
        pub origin_code: String,
        #[sea_orm(column_name = "origin_name")]
        pub origin_name: String,
        pub province: Option<String>,
        pub location: Option<String>,
        pub climate: Option<String>,
        pub soil: Option<String>,
        pub description: Option<String>,
        pub create_time: DateTime,
        pub update_time: DateTime,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod material {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "herb_material")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "material_code")]
        pub material_code: String,
        #[sea_orm(column_name = "material_name")]
        pub material_name: String,
        #[sea_orm(column_name = "category_id")]
        pub category_id: i32,
        pub description: Option<String>,
        pub status: i32,
        pub create_time: DateTime,
        pub update_time: DateTime,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod origin_material {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "herb_origin_material")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "origin_id")]
        pub origin_id: i32,
        #[sea_orm(column_name = "material_id")]
        pub material_id: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub use category::{ActiveModel as CategoryActiveModel, Column as CategoryColumn, Entity as CategoryEntity, Model as Category};
pub use origin::{ActiveModel as OriginActiveModel, Column as OriginColumn, Entity as OriginEntity, Model as Origin};
pub use material::{ActiveModel as MaterialActiveModel, Column as MaterialColumn, Entity as MaterialEntity, Model as Material};
pub use origin_material::{ActiveModel as OriginMaterialActiveModel, Column as OriginMaterialColumn, Entity as OriginMaterialEntity, Model as OriginMaterial};