pub struct CreateItemDto {
    pub title: String,
}

pub struct CreateItemCommand {
    pub title: String,
    pub actor_id: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ValidationFailure(pub &'static str);

pub fn bind_create_command(
    dto: CreateItemDto,
    verified_actor_id: u64,
) -> Result<CreateItemCommand, ValidationFailure> {
    let trimmed = dto.title.trim();
    if trimmed.is_empty() {
        return Err(ValidationFailure("title cannot be empty"));
    }
    Ok(CreateItemCommand {
        title: trimmed.to_string(),
        actor_id: verified_actor_id,
    })
}
