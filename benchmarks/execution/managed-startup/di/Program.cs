using Microsoft.Extensions.DependencyInjection;

var services = new ServiceCollection();
services.AddSingleton(new Message("Hello from DI"));
using var provider = services.BuildServiceProvider();
Console.WriteLine(provider.GetRequiredService<Message>().Text);

record Message(string Text);
