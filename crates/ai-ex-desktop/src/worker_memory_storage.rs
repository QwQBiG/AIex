use super::*;

pub(super) async fn execute(
    client: &ControlClient,
    mut commands: tokio::sync::mpsc::Receiver<WorkerCommand>,
    events: &Sender<WorkerEvent>,
) {
    while let Some(command) = commands.recv().await {
        let WorkerCommand::MemoryStorage {
            request_id,
            instance_id,
        } = command
        else {
            continue;
        };
        let result = match tokio::time::timeout(
            Duration::from_secs(5),
            client.send(ControlCommand::CheckMemoryStorage { instance_id }),
        )
        .await
        {
            Ok(Ok(ControlPayload::MemoryStorage(observation)))
                if observation.instance_id == instance_id =>
            {
                Ok(observation)
            }
            _ => Err(()),
        };
        if !emit(events, WorkerEvent::MemoryStorage { request_id, result }) {
            return;
        }
    }
}
