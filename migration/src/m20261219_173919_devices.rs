use sea_orm_migration::{prelude::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261219_173919_devices"
    }
}

#[derive(DeriveIden)]
enum Devices {
    Table,
    Id,
    Name,
    Model,
    Category,
    Online,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Devices::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Devices::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key()
                    )
                    .col(
                        ColumnDef::new(Devices::Name)
                            .string()
                            .not_null()
                    )
                    .col(
                        ColumnDef::new(Devices::Model)
                            .string()
                            .not_null()
                    )
                    .col(
                        ColumnDef::new(Devices::Category)
                            .string()
                            .not_null()
                    )
                    .col(
                        ColumnDef::new(Devices::Online)
                            .boolean()
                            .not_null()
                    )
                    .to_owned()
            ).await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        todo!();
    }
}
